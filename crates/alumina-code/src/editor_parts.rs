//! The parts an egui text editor built on [`TextEdit`](egui::TextEdit) needs, shared by the
//! editors in this workspace so they do not each carry their own copy.
//!
//! These are deliberately part of the public API: an editor that wants Enter/Tab handling,
//! IME tracking and a one-step undo has to reach them. They are small, they do not change
//! often, and every editor here uses them the same way.

use std::ops::Range;

use egui::text::{CCursor, CCursorRange};
use egui::text_edit::{TextEditOutput, TextEditState};
use egui::{Context, Event, Id, ImeEvent, Key, Ui};

/// The byte offset of char `c` in `s`; past the end, `s.len()`.
pub fn char_to_byte(s: &str, c: usize) -> usize {
    s.char_indices().nth(c).map_or(s.len(), |(b, _)| b)
}

/// The char index of byte `b` in `s`; past the end, the char count.
pub fn byte_to_char(s: &str, b: usize) -> usize {
    s.char_indices().take_while(|(i, _)| *i < b).count()
}

/// The selection of the editor `id` in bytes of `text`; `None` if it has no cursor yet.
pub fn selection(ctx: &Context, id: Id, text: &str) -> Option<Range<usize>> {
    let range = TextEditState::load(ctx, id)?.cursor.char_range()?;
    let [start, end] = range.sorted_cursors();
    Some(char_to_byte(text, start.index.0)..char_to_byte(text, end.index.0))
}

/// The char cursor range covering `bytes` of `text`.
pub fn char_range(text: &str, bytes: Range<usize>) -> CCursorRange {
    CCursorRange::two(
        CCursor::new(byte_to_char(text, bytes.start)),
        CCursor::new(byte_to_char(text, bytes.end)),
    )
}

/// Select `bytes` of `text` in the editor `id`.
pub fn set_selection(ctx: &Context, id: Id, text: &str, bytes: Range<usize>) {
    let mut state = TextEditState::load(ctx, id).unwrap_or_default();
    state.cursor.set_char_range(Some(char_range(text, bytes)));
    state.store(ctx, id);
}

/// Apply `edit` to the editor `id` holding `text`, as one step for its undo.
///
/// `E` is any edit type with an `apply(&self, text: &mut String)` and a `selection` field —
/// [`crate::indent::Edit`] and the Markdown commands' edit both qualify.
pub fn apply<E>(ctx: &Context, id: Id, text: &mut String, edit: &E)
where
    E: Editable,
{
    let mut state = TextEditState::load(ctx, id).unwrap_or_default();
    let mut undoer = state.undoer();
    if let Some(before) = state.cursor.char_range() {
        undoer.add_undo(&(before, text.clone()));
    }
    edit.apply(text);
    let after = char_range(text, edit.selection().clone());
    state.cursor.set_char_range(Some(after));
    undoer.add_undo(&(after, text.clone()));
    state.set_undoer(undoer);
    state.store(ctx, id);
}

/// Follow the IME through `events`, starting `composing` or not, and drop each Enter
/// pressed while a composition is open: it commits the conversion. Native and web
/// integrations drop such an Enter themselves, but an integration that delivers an Enter
/// key with the commit would have egui turn it into a newline.
///
/// Returns whether a composition is still open, and whether `events` hold a preedit or a
/// commit.
pub fn take_ime_enters(events: &mut Vec<Event>, mut composing: bool) -> (bool, bool) {
    let mut ime = false;
    events.retain(|e| match e {
        Event::Ime(ImeEvent::Preedit { text, .. }) => {
            ime = true;
            composing = !text.is_empty();
            true
        }
        Event::Ime(ImeEvent::Commit(_)) => {
            ime = true;
            composing = false;
            true
        }
        // egui-winit discards winit's `Ime::Enabled`/`Disabled`; this is for other
        // integrations.
        #[allow(deprecated)]
        Event::Ime(ImeEvent::Disabled) => {
            composing = false;
            true
        }
        // Plain typing: whatever composition there was is over.
        Event::Text(_) => {
            composing = false;
            true
        }
        Event::Key {
            key: Key::Enter,
            pressed: true,
            ..
        } => !composing,
        _ => true,
    });
    (composing, ime)
}

/// Scroll the primary cursor of `out` into view, as the `TextEdit` does after its own edits.
/// (Its cursor blink cannot be reset from outside egui.)
pub fn scroll_to_cursor(ui: &Ui, out: &TextEditOutput) {
    let galley = &out.galley;
    // From the state: `cursor_range` is `None` while the focus comes back from a toolbar.
    let Some(range) = out.state.cursor.range(galley) else {
        return;
    };
    let offset = out.galley_pos.to_vec2() - egui::vec2(galley.rect.left(), 0.0);
    let rect = galley.pos_from_cursor(range.primary).translate(offset);
    ui.scroll_to_rect(rect, None);
}
/// An edit that can be applied to a text and reports where the cursor lands after.
pub trait Editable {
    /// Apply the edit to `text`.
    fn apply(&self, text: &mut String);
    /// The selection, in bytes of the edited text, after the edit.
    fn selection(&self) -> Range<usize>;
}

impl Editable for crate::indent::Edit {
    fn apply(&self, text: &mut String) {
        crate::indent::Edit::apply(self, text)
    }
    fn selection(&self) -> Range<usize> {
        self.selection.clone()
    }
}
