// Copyright 2019-2026 ChainSafe Systems
// SPDX-License-Identifier: Apache-2.0, MIT

//! This module contains the migration logic for the `NV28` (Daybreak) upgrade.
//!
//! FIP-XXXX Daybreak: Restore Equal Sector Quality and Burn Mining Reserve
//! - Linear VDWM transition from 10x to 1x over 12 months (1,051,200 epochs)
//! - Burns remaining mining reserve (~283M FIL) at upgrade height
//! - See: https://github.com/filecoin-project/FIPs/discussions/1238
mod migration;

/// Run migration for `NV28` (Daybreak). This should be the only exported method
/// in this module.
pub use migration::run_migration;

use crate::{define_system_states, impl_system, impl_verifier};

// TODO(daybreak): Update to v18::State when fil_actor_system_state publishes v18.
// For now, we re-use v17 states since the system actor state structure doesn't
// change in this upgrade — only the miner actor logic changes (VDWM transition)
// and a balance transfer (reserve burn) is needed.
define_system_states!(
    fil_actor_system_state::v17::State,
    fil_actor_system_state::v17::State
);

impl_system!();
impl_verifier!();
