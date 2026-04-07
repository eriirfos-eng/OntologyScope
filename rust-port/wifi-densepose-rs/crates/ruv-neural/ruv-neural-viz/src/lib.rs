// SPDX-License-Identifier: LicenseRef-BSL-1.1
// RFI-IRFOS Resonant Edge Suite — OntologyScope
// Copyright (C) 2026 RFI-IRFOS. All rights reserved.
// This software is licensed under the Business Source License 1.1 until 2030-04-03.
// See LICENSE-BSL in the repository root for details.

//! RFI-IRFOS Neural Viz — Brain topology visualization data structures and ASCII rendering.
//!
//! This crate provides:
//! - **Layout algorithms**: Force-directed, anatomical (MNI), and circular layouts
//! - **Color mapping**: Cool-warm, viridis, and module-color schemes
//! - **ASCII rendering**: Terminal-friendly graph, mincut, sparkline, and dashboard views
//! - **Export**: D3.js JSON, Graphviz DOT, GEXF, and CSV timeline formats
//! - **Animation**: Frame generation from temporal brain graph sequences

pub mod animation;
pub mod ascii;
pub mod colormap;
pub mod export;
pub mod layout;

pub use animation::{AnimatedEdge, AnimatedNode, AnimationFrame, AnimationFrames, LayoutType};
pub use colormap::ColorMap;
pub use layout::{AnatomicalLayout, ForceDirectedLayout};
