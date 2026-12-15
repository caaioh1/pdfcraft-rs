//! The top slot: the menus, the mode switch, the document buttons, Export and the command search.

use craft::behavior::{IconId, Mixed};
use craft::keymap::CommandRef;
use craft::theme::Variant;
use craft::ui::bars::{Bar, BarKind};
use craft::ui::buttons::{Button, CommandSearch, IconButton};
use craft::ui::choice::Segmented;
use craft::ui::contract::{Bind, Entry, Pad, PopupKind, Props as _, Show as _, ShowContainer as _, Trigger};
use craft::ui::layout_components::Row;
use craft::ui::menu::{HelpEntry, Menu, MenuItem};
use craft::ui::patterns::panels::CommandPalette;
use craft::ui::runtime::commands::{FireSource, fire};

use pdfcraft_engine::catalog::{Availability, TOOL_GROUPS};

use crate::menus::mode_command;
use crate::{Mode, PdfCraftApp};

/// The modes the switch offers, with their English labels. All tools is a button of its own beside it.
const MODES: [(Mode, &str); 5] =
    [(Mode::Read, "Read"), (Mode::Comment, "Comment"), (Mode::Edit, "Edit"), (Mode::Convert, "Convert"), (Mode::Sign, "Sign")];

/// Room the mode bar's parts take, in points, for deciding what gives way in a narrow window.
const ALL_TOOLS_WIDTH: f32 = 104.0;
const SWITCH_WIDTH: f32 = 360.0;
const SEARCH_FIELD_WIDTH: f32 = 256.0;
const ICON_WIDTH: f32 = 36.0;
const DOCUMENT_BUTTONS_WIDTH: f32 = 3.0 * ICON_WIDTH;
const EXPORT_WIDTH: f32 = 104.0;

/// What the mode bar shows in `width`: the parts give way in turn, so they never overlap.
struct Fit {
    compact_search: bool,
    document_buttons: bool,
    switch: bool,
    export_label: bool,
}

impl Fit {
    fn new(width: f32) -> Self {
        let mut need = ALL_TOOLS_WIDTH + SWITCH_WIDTH + SEARCH_FIELD_WIDTH + DOCUMENT_BUTTONS_WIDTH + EXPORT_WIDTH;
        // Production replaces the search field with its icon when the field cannot keep its minimum width.
        let compact_search = width < need;
        if compact_search {
            need -= SEARCH_FIELD_WIDTH - ICON_WIDTH;
        }
        // Then the document buttons give way; their commands stay in the menus and on their shortcuts.
        let document_buttons = width >= need;
        if !document_buttons {
            need -= DOCUMENT_BUTTONS_WIDTH;
        }
        // Then All tools and the switch fold into one Modes menu button.
        let switch = width >= need;
        if !switch {
            need -= ALL_TOOLS_WIDTH + SWITCH_WIDTH - ICON_WIDTH;
        }
        // Last, Export keeps its menu behind an icon.
        Fit { compact_search, document_buttons, switch, export_label: width >= need }
    }
}

/// Draw the menus, the mode switch and the buttons after it, then the command palette over them.
pub(super) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let hidden = app.hidden_interface();
    let menus = app.native_menu.is_none() && !hidden.menubar;
    Row::new().fill().show(ui, |ui, _| {
        if menus {
            // The mode bar insets its controls by the control pad. Give the menu titles the same inset.
            Row::new().pad(Pad::Control).show(ui, |ui, _| app.menu_bar_ui(ui));
        }
        let fit = Fit::new(ui.available_width());
        // A mode shows its tools panel. With the panel closed no mode is picked, so picking the same mode again
        // (by pointer, keyboard or accessibility) reopens it. Read keeps the panel as it is, so it stays picked.
        let shown = (app.mode != Mode::AllTools && (app.mode == Mode::Read || app.left_open())).then_some(app.mode);
        Bar::new(tl!("Modes"), BarKind::Tool)
            .trailing(|ui, _| {
                if hidden.toolbar {
                    return;
                }
                if fit.compact_search {
                    IconButton::command(IconId::new("search"), "view.palette").label(tl!("Find tools and commands")).show(ui);
                } else {
                    CommandSearch::new("view.palette", tl!("Find tools and commands")).show(ui);
                }
                // Production puts the search first and the document buttons at the right edge.
                if fit.document_buttons {
                    IconButton::command(IconId::new("info"), "file.properties").show(ui);
                    IconButton::command(IconId::new("save"), "file.save").show(ui);
                    IconButton::command(IconId::new("printer"), "print.dialog").show(ui);
                }
                export_menu(ui, fit.export_label);
            })
            .show(ui, |ui, _| {
                if hidden.toolbar {
                    return;
                }
                if !fit.switch {
                    modes_menu(ui);
                    return;
                }
                Button::command(mode_command(Mode::AllTools)).label(tl!("All tools")).icon(IconId::new("layout_grid")).show(ui);
                let entries: Vec<Entry<Mode>> = MODES.iter().map(|(mode, label)| Entry::new(*mode, tl!(*label))).collect();
                let value = shown.map_or(Mixed::Mixed, Mixed::Same);
                let landed = Segmented::new(tl!("Modes"), Bind::given(value), &entries).show(ui).events.landed().copied();
                if let Some(mode) = landed {
                    fire(ui.ctx(), mode_command(mode), FireSource::Pointer);
                }
            });
    });
    if app.palette_open {
        let ctx = ui.ctx().clone();
        let entries = palette_entries(app, &ctx);
        CommandPalette::new(tl!("Find tools and commands"), &entries, Bind::bound(&mut app.palette_open)).show(ui);
    }
}

/// All tools and the modes, in a menu behind one button, for a window too narrow for the switch. The rows'
/// marks come from the commands' checked state.
fn modes_menu(ui: &mut egui::Ui) {
    let button = IconButton::new(IconId::new("layout_grid")).label(tl!("Modes")).popup(PopupKind::Menu).show(ui);
    Menu::new(tl!("Modes")).opened_by(&button.response, Trigger::Press).show(ui, |ui, _| {
        for (mode, label) in std::iter::once((Mode::AllTools, "All tools")).chain(MODES) {
            MenuItem::command(mode_command(mode)).label(tl!(label)).show(ui);
        }
    });
}

/// Export: a primary button whose menu holds Save as and every registered export command, each enabled as its
/// command is. Without room for its label it is an icon button with the same menu.
fn export_menu(ui: &mut egui::Ui, label: bool) {
    let opener = if label {
        Button::new(tl!("Export")).variant(Variant::PRIMARY).trailing_icon(IconId::new("chevron_down")).show(ui).response
    } else {
        IconButton::new(IconId::new("file-output")).label(tl!("Export")).popup(PopupKind::Menu).show(ui).response
    };
    Menu::new(tl!("Export")).opened_by(&opener, Trigger::Press).show(ui, |ui, _| {
        MenuItem::command("file.save_as").show(ui);
        for spec in pdfcraft_engine::commands::COMMANDS.iter().filter(|s| s.id.starts_with("export.")) {
            MenuItem::command(spec.id).show(ui);
        }
    });
}

/// What the palette searches: the menus' commands, the modes, each ready tool group, and the catalogue items
/// that are not commands of their own.
fn palette_entries(app: &PdfCraftApp, ctx: &egui::Context) -> Vec<HelpEntry> {
    let mut entries = app.menu_bar(ctx).help_entries(crate::menus::shell_target(ctx), &crate::menus::layout_options());
    for (mode, label) in std::iter::once((Mode::AllTools, "All tools")).chain(MODES) {
        entries.push(HelpEntry::new(mode_command(mode), tl!(label)).with_path([tl!("Modes")]));
    }
    for group in TOOL_GROUPS {
        if group.availability == Availability::Ready {
            let select = CommandRef::with_params("tool.group", serde_json::json!({ "group": group.id }));
            entries.push(HelpEntry::new(select, tl!(group.label)).with_path([tl!("Tool")]));
        }
        for section in group.sections {
            for item in section.items {
                if item.availability == Availability::Ready && pdfcraft_engine::commands::command(item.command).is_none() {
                    entries.push(HelpEntry::new(item.command, tl!(item.label)).with_path([tl!(group.label)]));
                }
            }
        }
    }
    entries
}
