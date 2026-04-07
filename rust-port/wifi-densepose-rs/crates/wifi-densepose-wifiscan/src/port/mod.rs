// SPDX-License-Identifier: LicenseRef-BSL-1.1
// RFI-IRFOS Resonant Edge Suite — OntologyScope
// Copyright (C) 2026 RFI-IRFOS. All rights reserved.
// This software is licensed under the Business Source License 1.1 until 2030-04-03.
// See LICENSE-BSL in the repository root for details.

//! Port definitions for the BSSID Acquisition bounded context.
//!
//! Hexagonal-architecture ports that abstract the WiFi scanning backend,
//! enabling Tier 1 (netsh), Tier 2 (wlanapi FFI), and test-double adapters
//! to be swapped transparently.

mod scan_port;

pub use scan_port::WlanScanPort;
