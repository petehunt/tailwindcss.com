//! Types that cross the boundary.
//!
//! This crate is the only one both the client and server crates may depend on.
//! Keeping the shared types here — rather than reaching across with
//! `cfg(target_arch)` — is what keeps the two targets independent: the server
//! crate is free to use the filesystem and native TLS, and the client crate is
//! free to be small.

use next_rs::DeriveTsType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, DeriveTsType)]
#[serde(rename_all = "camelCase")]
pub struct Sponsor {
    pub name: String,
    pub href: String,
    pub tier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, DeriveTsType)]
#[serde(rename_all = "camelCase")]
pub struct HeroProps {
    pub headline: String,
    pub subhead: String,
    /// Utility names called out inline in the subhead.
    pub utilities: Vec<String>,
}

/// Props Rust computes for whatever fills the hero's `cta` slot.
///
/// The author supplies the rest; this is the half that has to come from the
/// server because it depends on data the client does not have.
#[derive(Debug, Clone, Serialize, Deserialize, DeriveTsType)]
#[serde(rename_all = "camelCase")]
pub struct HeroCtaProps {
    pub docs_href: String,
    pub star_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, DeriveTsType)]
#[serde(rename_all = "camelCase")]
pub struct PartnersProps {
    pub sponsors: Vec<Sponsor>,
}

#[derive(Debug, Clone, Serialize, Deserialize, DeriveTsType)]
#[serde(rename_all = "camelCase")]
pub struct Feature {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, DeriveTsType)]
#[serde(rename_all = "camelCase")]
pub struct FeatureGridProps {
    pub eyebrow: String,
    pub heading: String,
    pub features: Vec<Feature>,
}

/// Props Rust computes for the feature grid's interactive demo slot.
#[derive(Debug, Clone, Serialize, Deserialize, DeriveTsType)]
#[serde(rename_all = "camelCase")]
pub struct DemoProps {
    /// Pre-tokenized so the client island does not re-parse on every render.
    pub classes: Vec<String>,
    pub example_html: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, DeriveTsType)]
#[serde(rename_all = "camelCase")]
pub struct ShowcaseProps {
    pub heading: String,
    pub blurb: String,
    pub images: Vec<String>,
}

/// Props for the slot holding the explainer's animated editor/terminal demo.
///
/// Empty of data: the demo owns its own timeline. It exists so the slot is
/// typed rather than `unknown`, which is what makes the fill checkable.
#[derive(Debug, Clone, Serialize, Deserialize, DeriveTsType)]
#[serde(rename_all = "camelCase")]
pub struct ExplainerDemoProps {
    /// Which timeline the demo should play. Chosen on the server so the client
    /// island does not have to branch during hydration.
    pub timeline: String,
}
