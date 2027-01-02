// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! The motion of a selection that moves (the highlight of a segment control, the indicator of the tabs, K0215): one time and one curve for the app, so every
//! control that shows "this one is chosen now" moves the same way.

/// How long the selection takes to move to the item chosen: 180 ms.
pub const SELECTION_SECONDS: f32 = 0.18;

/// Standard panel/tab entrance transition duration (ms) for smooth Fluent-style glides.
pub const PANEL_TRANSITION_MS: u64 = 220;

/// Subtle filter/list transition duration (ms) for crisp state switches.
pub const FILTER_TRANSITION_MS: u64 = 160;

/// Modal dialog entrance transition duration (ms).
pub const DIALOG_TRANSITION_MS: u64 = 200;

/// Right inspector sidebar entrance transition duration (ms).
pub const SIDEBAR_TRANSITION_MS: u64 = 180;

/// Floating toast entrance transition duration (ms).
pub const TOAST_TRANSITION_MS: u64 = 240;

/// Hero/tab entrance transition duration (ms) for silky Animate-UI style glides.
pub const HERO_ENTRANCE_MS: u64 = 340;

/// Staggered card cascade total duration (ms) for multi-card shelves.
pub const STAGGER_ENTRANCE_MS: u64 = 540;

/// Smooth exponential deceleration (`1 - 2^(-10t)`): Apple / Animate-UI signature settle.
pub fn ease_out_expo(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t >= 1. { 1. } else { 1. - 2f32.powf(-10. * t) }
}

/// Subtle spring-like settle with gentle overshoot (`c1 = 1.25`), crisp without bounce fatigue.
pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let c1 = 1.25;
    let c3 = c1 + 1.;
    1. + c3 * (t - 1.).powi(3) + c1 * (t - 1.).powi(2)
}

/// Symmetrical smooth curve for subtle ambient transitions.
#[allow(dead_code)]
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t < 0.5 { 4. * t * t * t } else { 1. - (-2. * t + 2.).powi(3) / 2. }
}

/// Computes normalized progress (`0..=1`) for card `index` inside a single staggered timeline `t`.
pub fn stagger_t(t: f32, index: usize, step: f32, span: f32) -> f32 {
    let start = (index as f32) * step;
    ((t - start) / span.max(0.05)).clamp(0., 1.)
}

/// The ease-out cubic `1 - (1 - t)^3` of `t` (0..1): fast at first, slowing to a stop where the selection ends.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3)
}

/// How far (0..1, eased) a selection that started moving `elapsed` seconds ago has gone, and whether it is still moving.
pub fn selection_progress(elapsed: f32) -> (f32, bool) {
    let t = (elapsed / SELECTION_SECONDS).min(1.);
    (ease_out_cubic(t), t < 1.)
}
