// SPDX-License-Identifier: LicenseRef-BSL-1.1
// RFI-IRFOS Resonant Edge Suite — OntologyScope
// Copyright (C) 2026 RFI-IRFOS. All rights reserved.
// This software is licensed under the Business Source License 1.1 until 2030-04-03.
// See LICENSE-BSL in the repository root for details.

//! Domain types for the BSSID Acquisition bounded context (ADR-022).

pub mod bssid;
pub mod frame;
pub mod registry;
pub mod result;

pub use bssid::{BandType, BssidId, BssidObservation, RadioType};
pub use frame::MultiApFrame;
pub use registry::{BssidEntry, BssidMeta, BssidRegistry, RunningStats};
pub use result::EnhancedSensingResult;
