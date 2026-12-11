//! The dock's focus dimming (`DockConfig::dim_unfocused`) follows the group, not the panel: every panel of the group that
//! holds the current panel is lifted, so a tab picked inside the current group appears lifted and does not fade up.

use super::Numbered;
use craft_behavior::Axis;
use craft_behavior::dock::{Layout, Node, SplitSize, Workspace};
use craft_ui::contract::{Bind, BodyCx, Tracked};
use craft_ui::docking::{DockConfig, DockPanels, PanelKey, dim_of};
use craft_ui::patterns::dock::DockArea;
use craft_ui::testing::{Fixture, trial};
use egui::{Ui, Vec2};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// How far, in percent, the groups away from the current panel sink in these trials.
const PERCENT: u8 = 45;

/// The `Ui` id each panel's body was last shown under, by panel.
type Ids = Rc<RefCell<HashMap<usize, egui::Id>>>;

struct Panels(Ids);

impl DockPanels<usize> for Panels {
    fn body(&mut self, panel: &usize, ui: &mut Ui, _: &mut BodyCx<'_>) {
        if !ui.is_sizing_pass() {
            self.0.borrow_mut().insert(*panel, ui.scope_id());
        }
    }
}

/// Group A (panels 0 and 1 as tabs) beside group B (panel 2), dimmed; the host's current panel is in the cell.
fn dimmed_groups() -> (Fixture, Rc<Cell<usize>>, Ids) {
    let root = Node::split(Axis::X, SplitSize::Ratio(0.5), Node::tabs(vec![0, 1], 0), Node::tabs(vec![2], 0));
    let mut workspace = Arc::new(Workspace::new(Layout::new(Some(root), Vec::new())));
    let current = Rc::new(Cell::new(0));
    let (named, specs) = (Rc::clone(&current), Tracked::new(Numbered));
    let ids = Ids::default();
    let shown = Rc::clone(&ids);
    let mut fixture = Fixture::new(move |ui| {
        let mut panels = Panels(Rc::clone(&shown));
        let config = DockConfig::default().dim_unfocused(Some(PERCENT));
        let _ = DockArea::new("Dock", Bind::bound(&mut workspace), &specs, &mut panels, config).current_panel(named.get()).show(ui);
    });
    fixture.room(Vec2::new(1200.0, 600.0)).settle();
    (fixture, current, ids)
}

/// The amount the dock settled on for `panel`.
fn amount(fixture: &Fixture, panel: usize) -> u8 {
    dim_of(fixture.ctx(), PanelKey::of(&panel))
}

/// The group that shows the current panel is lifted whole, the other group is sunk, and picking another tab of the
/// current group leaves the picked panel lifted from its first pass: it does not start sunk and fade up.
#[trial]
fn a_tab_picked_inside_the_current_group_is_lifted_at_once() {
    let (mut fixture, current, _) = dimmed_groups();
    assert_eq!(amount(&fixture, 0), 0, "the current panel is lifted");
    assert_eq!(amount(&fixture, 1), 0, "so is its group's other tab, shown or not");
    assert_eq!(amount(&fixture, 2), PERCENT, "the other group is sunk");

    current.set(1);
    fixture.frame(Vec::new());
    assert!(amount(&fixture, 1) < PERCENT, "the picked tab is not sunk on its first pass");
    assert_eq!(amount(&fixture, 1), 0, "it stays lifted");
    assert_eq!(amount(&fixture, 2), PERCENT, "the other group stays sunk");
}

/// Moving the current panel to the other group fades: the group it leaves starts lifted and the one it enters starts sunk,
/// and each settles on its target.
#[trial]
fn the_group_the_current_panel_leaves_fades_down_and_the_one_it_enters_fades_up() {
    let (mut fixture, current, _) = dimmed_groups();
    current.set(2);
    fixture.frame(Vec::new());
    assert!(amount(&fixture, 0) < PERCENT && amount(&fixture, 2) > 0, "the fade has begun, neither group jumps");
    fixture.idle(60);
    assert_eq!((amount(&fixture, 0), amount(&fixture, 1), amount(&fixture, 2)), (PERCENT, PERCENT, 0), "and settles");
}

/// A panel's body is shown under the same `Ui` id, so the ids of its widgets, whether its group is sunk, fading or
/// lifted: a press that focuses a sunk panel does not change the ids under the pointer mid-drag.
#[trial]
fn a_panels_body_keeps_its_id_as_its_group_goes_from_sunk_to_current() {
    let (mut fixture, current, ids) = dimmed_groups();
    let sunk = ids.borrow().get(&2).copied().expect("the other group's body is shown");
    assert_eq!(amount(&fixture, 2), PERCENT, "the panel starts sunk");

    current.set(2);
    fixture.frame(Vec::new());
    assert!(amount(&fixture, 2) > 0, "mid-fade");
    assert_eq!(ids.borrow().get(&2), Some(&sunk), "the id is the same while it fades");
    fixture.idle(60);
    assert_eq!(amount(&fixture, 2), 0, "settled lifted");
    assert_eq!(ids.borrow().get(&2), Some(&sunk), "and the same lifted");
}
