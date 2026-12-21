//! Arrange the slide editor, presenter view and library, and choose slide layouts.
use tenko_workspace_sdk::{export_workspace, EditorView, Kind, Part, Slot, BREAK};

/// Reorder these parts to change the starting layout of new files. Existing
/// documents and canonical storage are independent of this preference.
fn new_document(choice: &str) -> &'static [&'static str] {
    match choice {
        "meeting" => &["agenda", "decisions", "actions"],
        "review" => &["goals", "progress", "risks", "actions"],
        "proposal" => &["problem", "approach", "results", "actions"],
        _ => &[],
    }
}

/// Customize what this editor offers. No document values are available here.
fn editor_tools(setting: tenko_workspace_sdk::EditorSetting<'_>) -> Vec<tenko_workspace_sdk::EditorTool> {
    use tenko_workspace_sdk::{EditorSetting::NewSlide, EditorTool::*};
    // Each box is left, top, width, height (percent), then text size (pt).
    // Keep boxes inside the slide and separate. Tenko creates the text.
    match setting {
        NewSlide("comparison") => vec![
            Title(6, 6, 88, 16, 36),
            Body(6, 26, 42, 62, 20),
            Body(52, 26, 42, 62, 20),
        ],
        NewSlide("section") => vec![Title(8, 30, 84, 20, 44), Subtitle(8, 54, 84, 16, 24)],
        NewSlide("blank") => vec![Blank],
        NewSlide(_) => vec![Title(6, 6, 88, 16, 36), Body(6, 26, 88, 62, 20)],
        _ => vec![],
    }
}

// Tenko's own presentation editor, presenter console and library, arranged by
// the `editor-view` setting (editors `deck`, `show` and `library`). Tenko
// sends only that choice, draws every slide and file and runs every command.
// - deck parts, in display order. `toolbar` (required) is a bar of up to six
//   groups split by BREAK: new-slide, present and presenter-view (all three
//   required), second-slide, duplicate-slide, delete-slide, move-up,
//   move-down, text-box, picture, background, delete-shape, zoom-out,
//   zoom-in, zoom-fit and notes (the speaker notes toggle). `rail` (required,
//   before the canvas) lists the slides with their `number` and `title`.
//   `canvas` is the slide. `notes` (after the canvas) is the speaker notes
//   pane: left out, it starts closed and the toolbar keeps a Notes toggle.
//   `format` (required) is the text bar of up to four groups: bold, italic,
//   underline, size, align, list, color and fill. A bar listed before
//   `canvas` sits above the slide, after it below.
// - show parts: `bar` (required, up to two groups: pause, restart and end,
//   which is required; the first group follows the timer, the second sits at
//   the far right), `canvas` (the current slide), the `next` and `notes`
//   panes beside it in order (either may be left out), and `controls`
//   (required, up to three groups: previous and next, both required, black,
//   smaller and larger; smaller and larger otherwise stay above the notes).
// - library tools: Create and Open as `create` and `open` (both required).
//   Parts: `heading` (the title and subtitle), then `favorites` and `recent`
//   (required) in order. Columns: type, size or modified after Name.
// A command's caption (the second string of its Slot) follows Tenko's label
// in its tooltip; with a caption, an icon from that command's short list
// replaces the glyph of an icon button. Tenko keeps its own editor for a view
// it cannot read. Keep `standard` first: it reproduces Tenko's layout.
const DECK: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: &[],
    parts: &[
        Part {
            tools: &[
                Slot("new-slide", "", ""), Slot("second-slide", "", ""), Slot("duplicate-slide", "", ""),
                Slot("delete-slide", "", ""), Slot("move-up", "", ""), Slot("move-down", "", ""),
                BREAK,
                Slot("text-box", "", ""), Slot("picture", "", ""), Slot("background", "", ""), Slot("delete-shape", "", ""),
                BREAK,
                Slot("zoom-out", "", ""), Slot("zoom-in", "", ""), Slot("zoom-fit", "", ""),
                BREAK,
                Slot("present", "", ""), Slot("presenter-view", "", ""),
            ],
            ..Part::of("toolbar", Kind::Bar)
        },
        Part { fields: &[("number", "Number")], ..Part::of("rail", Kind::List) },
        Part::of("canvas", Kind::Canvas),
        Part::of("notes", Kind::Pane),
        Part {
            tools: &[
                Slot("bold", "", ""), Slot("italic", "", ""), Slot("underline", "", ""),
                BREAK,
                Slot("size", "", ""), Slot("align", "", ""), Slot("list", "", ""),
                BREAK,
                Slot("color", "", ""), Slot("fill", "", ""),
            ],
            ..Part::of("format", Kind::Bar)
        },
    ],
};

// Compact: a tighter toolbar that starts with the present group and ends
// with the Notes toggle, the format bar above the slide, slide titles in the
// rail and the speaker notes closed until toggled.
const COMPACT: EditorView = EditorView {
    compact: true,
    tools: &[],
    columns: &[],
    parts: &[
        Part {
            tools: &[
                Slot("present", "", ""), Slot("presenter-view", "", ""),
                BREAK,
                Slot("new-slide", "", ""), Slot("second-slide", "", ""), Slot("duplicate-slide", "", ""),
                Slot("delete-slide", "", ""), Slot("move-up", "", ""), Slot("move-down", "", ""),
                BREAK,
                Slot("text-box", "", ""), Slot("picture", "", ""), Slot("background", "", ""), Slot("delete-shape", "", ""),
                BREAK,
                Slot("zoom-out", "", ""), Slot("zoom-in", "", ""), Slot("zoom-fit", "", ""), Slot("notes", "", ""),
            ],
            ..Part::of("toolbar", Kind::Bar)
        },
        Part {
            tools: &[
                Slot("bold", "", ""), Slot("italic", "", ""), Slot("underline", "", ""),
                BREAK,
                Slot("size", "", ""), Slot("align", "", ""), Slot("list", "", ""),
                BREAK,
                Slot("color", "", ""), Slot("fill", "", ""),
            ],
            ..Part::of("format", Kind::Bar)
        },
        Part { fields: &[("number", "Number"), ("title", "Title")], ..Part::of("rail", Kind::List) },
        Part::of("canvas", Kind::Canvas),
    ],
};

// The presenter console, the same for every choice: Pause and Restart after
// the timer, End at the far right, the next slide above the notes, and
// Previous, Black screen and Next below.
const SHOW: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: &[],
    parts: &[
        Part { tools: &[Slot("pause", "", ""), Slot("restart", "", ""), BREAK, Slot("end", "", "")], ..Part::of("bar", Kind::Bar) },
        Part::of("canvas", Kind::Canvas),
        Part::of("next", Kind::Pane),
        Part::of("notes", Kind::Pane),
        Part { tools: &[Slot("previous", "", ""), Slot("black", "", ""), Slot("next", "", "")], ..Part::of("controls", Kind::Bar) },
    ],
};

// The presentation library, the same for every choice: Tenko's actions in
// its order, the heading, Favorites then Recent, and Type, Size and Modified.
const LIBRARY: EditorView = EditorView {
    compact: false,
    tools: &[Slot("create", "", ""), Slot("open", "", "")],
    columns: &[("type", "Type"), ("size", "Size"), ("modified", "Modified")],
    parts: &[
        Part::of("heading", Kind::Summary),
        Part::of("favorites", Kind::Records),
        Part::of("recent", Kind::Records),
    ],
};

/// The presentation editor's, presenter console's and library's arrangement
/// for one `editor-view` choice. An unknown choice keeps Tenko's layout, and
/// an editor this package does not arrange gets none.
fn editor_view(editor: &str, choice: &str) -> Option<&'static EditorView> {
    match (editor, choice) {
        ("deck", "compact") => Some(&COMPACT),
        ("deck", _) => Some(&DECK),
        ("show", _) => Some(&SHOW),
        ("library", _) => Some(&LIBRARY),
        _ => None,
    }
}

// The host can offer the sequence computed by project() as a reviewed
// page order. Removing SlideOrder keeps the groups purely navigational.
export_workspace!(view = editor_view, document = new_document, editor = editor_tools);
