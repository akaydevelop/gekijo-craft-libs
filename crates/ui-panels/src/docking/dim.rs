//! How far a panel's group sinks while another panel is the current one, eased over a fade.
//!
//! `DockConfig::dim_unfocused` sinks the groups away from the current panel. A change of the current panel fades: each
//! panel has one animated amount, [`dim_amount`], that the dock's group and a host that paints on the panel's surfaces
//! both read, so every part of one panel sinks together.

use super::PanelKey;
use egui::{Context, Id};
use std::collections::HashMap;

/// How long a group takes to sink or lift, in seconds.
const FADE: f32 = 0.2;

/// The step, in percent, the amount moves in. A sunk token set is cached per amount, so a fade resolves a handful of
/// sets (`percent / STEP` at most) rather than one per frame.
const STEP: u8 = 3;

/// The id the amount of `panel` is animated under: the same for the dock and for a host reading it.
pub fn dim_id(panel: PanelKey) -> Id {
    crate::runtime::memory::unique(("dock dim", panel))
}

/// The amounts the dock settled on in its latest pass: what [`dim_of`] reads.
fn stored_id() -> Id {
    crate::runtime::memory::unique("dock dim amounts")
}

/// Keeps `amounts`, the dock's amount for each of its panels in this pass, for [`dim_of`].
#[doc(hidden)]
pub fn store_dims(ctx: &Context, amounts: HashMap<PanelKey, u8>) {
    ctx.data_mut(|data| data.insert_temp(stored_id(), amounts));
}

/// How far, in percent, the group showing `panel` is sunk now, as the dock settled on it in its latest pass
/// (`DockConfig::dim_unfocused`): a host painting on the panel's surfaces reads it so that all of the panel sinks
/// together. 0 for a panel the dock has not stored, or without the setting.
pub fn dim_of(ctx: &Context, panel: PanelKey) -> u8 {
    ctx.data(|data| data.get_temp::<HashMap<PanelKey, u8>>(stored_id()).and_then(|amounts| amounts.get(&panel).copied())).unwrap_or(0)
}

/// How far, in percent, the group of `panel` is sunk now: `percent` while it is `dimmed`, 0 while it is not, and in
/// between during a fade (0.2 s, ease-out, in either direction). It moves in steps of 3 percent and starts at rest:
/// the first call shows the target at once. A fade asks for repaints until it settles; at rest nothing does. With
/// egui's animations off (`animation_time` of 0) it jumps.
#[doc(hidden)]
pub fn dim_amount(ctx: &Context, panel: PanelKey, dimmed: bool, percent: u8) -> u8 {
    let percent = percent.min(100);
    let time = if ctx.global_style().animation_time > 0.0 { FADE } else { 0.0 };
    let t = ctx.animate_bool_with_time_and_easing(dim_id(panel), dimmed, time, egui::emath::easing::cubic_out);
    if t <= 0.0 {
        0
    } else if t >= 1.0 {
        percent
    } else {
        let stepped = (t * f32::from(percent) / f32::from(STEP)).round() as u8 * STEP;
        stepped.min(percent)
    }
}
