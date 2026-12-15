//! Side panels: the Tools panel, the rail and the open side panel.

use crate::support::AppHarness as _;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use pdfcraft_ui_egui::PdfCraftApp;

const FIXTURE: &[u8] = b"%PDF-1.7
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] >> endobj
trailer << /Root 1 0 R >>
%%EOF";

const WIDTH: f32 = 1400.0;
const NO_BOOKMARKS: &str = "This document has no bookmarks.";

fn harness_sized(size: egui::Vec2, setup: impl FnOnce(&mut PdfCraftApp) + 'static) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(size).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            app.open_bytes(&egui::Context::default(), "doc.pdf", None, FIXTURE.to_vec()).unwrap();
            setup(&mut app);
            app
        }
    });
    h.run_steps(6);
    h
}

fn harness(setup: impl FnOnce(&mut PdfCraftApp) + 'static) -> Harness<'static, PdfCraftApp> {
    harness_sized(egui::vec2(WIDTH, 900.0), setup)
}

/// The rail's Bookmarks button.
fn rail(h: &Harness<'static, PdfCraftApp>) -> egui::Rect {
    h.get_by_role_and_label(Role::Button, "Bookmarks").rect()
}

fn side(h: &Harness<'static, PdfCraftApp>) -> egui::Rect {
    h.get_by_label(NO_BOOKMARKS).rect()
}

/// The Tools panel's All tools header button.
fn tools(h: &Harness<'static, PdfCraftApp>) -> egui::Rect {
    h.get_by_label("Expand all tools").rect()
}

/// Toward the page from the rail: +1 with the rail on the left, -1 with it on the right.
fn toward_page(h: &Harness<'static, PdfCraftApp>) -> f32 {
    if rail(h).center().x < WIDTH / 2.0 { 1.0 } else { -1.0 }
}

/// Whether the side panel lies beside the rail, between it and the middle of the window, on whichever edge the rail is.
fn beside_rail(h: &Harness<'static, PdfCraftApp>) -> bool {
    let (side, rail) = (side(h), rail(h));
    if toward_page(h) > 0.0 {
        side.left() > rail.right() && side.right() < WIDTH / 2.0
    } else {
        side.right() < rail.left() && side.left() > WIDTH / 2.0
    }
}

/// The x of the dock divider next to the side panel, on its page side.
fn divider_x(h: &Harness<'static, PdfCraftApp>) -> f32 {
    let (side, dir) = (side(h), toward_page(h));
    let page_edge = if dir > 0.0 { side.right() } else { side.left() };
    h.get_all_by_label("Resize panels")
        .map(|n| n.rect().center().x)
        .filter(|x| (x - page_edge) * dir > 0.0 && (WIDTH / 2.0 - x) * dir > 0.0)
        .min_by(|a, b| ((a - page_edge) * dir).total_cmp(&((b - page_edge) * dir)))
        .expect("the side panel has a divider")
}

#[test]
fn read_mode_shows_the_side_panel_without_tools() {
    let mut h = harness(|app| app.set_option(&egui::Context::default(), "panel", "bookmarks").unwrap());
    h.set_option("mode", "read").unwrap();
    h.run_steps(4);
    assert!(h.query_by_label("Expand all tools").is_none());
    assert!(beside_rail(&h));
    // The rail closes and opens it there too.
    h.get_by_role_and_label(Role::Button, "Bookmarks").click();
    h.run_steps(4);
    assert!(h.query_by_label(NO_BOOKMARKS).is_none());
    h.get_by_role_and_label(Role::Button, "Bookmarks").click();
    h.run_steps(4);
    assert!(beside_rail(&h));
}

#[test]
fn a_dragged_width_is_remembered_across_restarts() {
    let mut h = harness(|app| app.set_option(&egui::Context::default(), "panel", "bookmarks").unwrap());
    let before = divider_x(&h);
    let dir = toward_page(&h);
    let edge = egui::pos2(before, side(&h).center().y);
    h.hover_at(edge);
    h.run_steps(1);
    h.drag_at(edge);
    h.run_steps(1);
    for i in 1..=4 {
        h.hover_at(edge + egui::vec2(10.0 * i as f32 * dir, 0.0));
        h.run_steps(1);
    }
    h.drop_at(edge + egui::vec2(40.0 * dir, 0.0));
    h.run_steps(3);
    let dragged = divider_x(&h);
    assert!((dragged - before) * dir > 20.0, "dragging the divider toward the page widens the panel: {before} -> {dragged}");
    let snapshot = h.state().settings_snapshot();
    let restored = harness(move |app| app.apply_settings(&snapshot));
    let after = divider_x(&restored);
    assert!((after - dragged).abs() <= 1.0, "{dragged} -> {after}");
}

#[test]
fn f4_toggles_the_side_panel_and_shift_f4_the_tools_panel() {
    let mut h = harness(|app| app.set_option(&egui::Context::default(), "panel", "bookmarks").unwrap());
    h.get_by_label(NO_BOOKMARKS);
    h.key_press(egui::Key::F4);
    h.run_steps(3);
    assert!(h.query_by_label(NO_BOOKMARKS).is_none());
    // F4 again reopens the panel that was open, not the default.
    h.key_press(egui::Key::F4);
    h.run_steps(3);
    h.get_by_label(NO_BOOKMARKS);
    assert!(tools(&h).left() < WIDTH / 2.0);
    // Shift+F4 closes Tools and leaves the side panel alone.
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F4);
    h.run_steps(3);
    assert!(h.query_by_label("Expand all tools").is_none());
    h.get_by_label(NO_BOOKMARKS);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F4);
    h.run_steps(3);
    h.get_by_label("Expand all tools");
}

/// The Open… button on the tab strip names the command by its `@id` row, in the interface
/// language (the way the menus do), not by the English command label (#8960).
#[test]
fn the_open_button_on_the_tab_strip_is_in_the_interface_language() {
    if crate::support::skip_without_catalogs("the_open_button_on_the_tab_strip_is_in_the_interface_language") {
        return;
    }
    let de = pdfcraft_ui_egui::i18n::Lang::from_code("de").unwrap();
    let expected = {
        pdfcraft_ui_egui::i18n::set_current(de);
        let expected = pdfcraft_ui_egui::i18n::menu_label("file.open", "Open…");
        pdfcraft_ui_egui::i18n::set_current(pdfcraft_ui_egui::i18n::Lang::EN);
        expected
    };
    if expected == "Open…" {
        eprintln!("skipping: German has no @id row for file.open");
        return;
    }
    let mut h = harness(|_| {});
    h.set_option("language", "de").unwrap();
    h.run_steps(2);
    assert!(h.query_by_label(&expected).is_some(), "the Open… button is in the interface language: {expected:?}");
    assert!(h.query_by_label("Open…").is_none(), "the Open… button is not in English when the translation exists");
}

/// Clicks the mode bar's tab for a workspace.
fn click_mode_tab(h: &mut Harness<'static, PdfCraftApp>, label: &str) {
    crate::support::mode_control(h, label).click();
    h.run_steps(4);
}

/// #8526: after the × closes Edit a PDF, clicking the Edit tab, already the workspace, opens the panel again
/// rather than leaving no way back but Shift+F4. With the panel open, the click leaves it open.
#[test]
fn the_current_mode_tab_reopens_its_closed_tool_panel() {
    let mut h = harness(|_| {});
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F4);
    h.run_steps(3);
    assert!(!h.state().left_open());
    click_mode_tab(&mut h, "All tools");
    h.get_by_label("Expand all tools");
    click_mode_tab(&mut h, "Edit");
    h.get_by_label("Close Edit a PDF").click();
    h.run_steps(4);
    assert!(!h.state().left_open(), "the × closes the Edit a PDF panel");
    click_mode_tab(&mut h, "Edit");
    assert!(h.state().left_open(), "the Edit tab opens the closed panel again");
    h.get_by_label("Close Edit a PDF");
    click_mode_tab(&mut h, "Edit");
    h.get_by_label("Close Edit a PDF");
}

#[test]
fn keyboard_and_accessibility_reopen_the_current_tool_panel() {
    let mut h = harness(|_| {});
    click_mode_tab(&mut h, "Edit");
    for key in [Some(egui::Key::Enter), Some(egui::Key::Space), None] {
        h.get_by_role_and_label(Role::Button, "Close Edit a PDF").click();
        h.run_steps(4);
        assert!(!h.state().left_open());
        let tab = crate::support::mode_control(&h, "Edit");
        assert_ne!(tab.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
        if let Some(key) = key {
            tab.focus();
            h.run_steps(2);
            h.key_press(key);
        } else {
            tab.click_accesskit();
        }
        h.run_steps(4);
        h.get_by_role_and_label(Role::Button, "Close Edit a PDF");
        assert!(h.state().left_open());
        let tab = crate::support::mode_control(&h, "Edit");
        assert_eq!(tab.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    }
}
