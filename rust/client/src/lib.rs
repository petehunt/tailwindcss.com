//! Client-side Rust, compiled to WASM and called from a worker.
//!
//! The work here is deliberately CPU-bound: parsing and sorting Tailwind class
//! strings. That is the shape of thing worth crossing a boundary for. Anything
//! that is mostly waiting belongs on the server.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Serialize, Deserialize)]
pub struct ParsedClass {
    pub variants: Vec<String>,
    pub utility: String,
    pub important: bool,
    pub arbitrary: bool,
}

/// Splits a Tailwind class into its variant chain and base utility.
///
/// Bracketed arbitrary values may contain `:`, so the split has to track
/// bracket depth rather than naively splitting on the separator.
fn parse_one(input: &str) -> ParsedClass {
    let (important, rest) = match input.strip_prefix('!') {
        Some(rest) => (true, rest),
        None => (false, input),
    };

    let bytes = rest.as_bytes();
    let mut depth = 0i32;
    let mut parts: Vec<&str> = Vec::new();
    let mut start = 0usize;

    for (i, b) in bytes.iter().enumerate() {
        match b {
            b'[' | b'(' => depth += 1,
            b']' | b')' => depth -= 1,
            b':' if depth == 0 => {
                parts.push(&rest[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&rest[start..]);

    let utility = parts.pop().unwrap_or("").to_owned();
    ParsedClass {
        arbitrary: utility.contains('[') || utility.contains('('),
        variants: parts.into_iter().map(str::to_owned).collect(),
        utility,
        important,
    }
}

#[wasm_bindgen]
pub fn parse_classes(input: &str) -> Result<JsValue, JsValue> {
    let parsed: Vec<ParsedClass> = input.split_whitespace().map(parse_one).collect();
    serde_wasm_bindgen::to_value(&parsed).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Sorts classes into Tailwind's canonical order: fewer variants first, then
/// alphabetically by utility. Roughly what `prettier-plugin-tailwindcss` does,
/// and genuinely CPU-bound on a large document.
#[wasm_bindgen]
pub fn sort_classes(input: &str) -> String {
    let mut parsed: Vec<(ParsedClass, &str)> =
        input.split_whitespace().map(|c| (parse_one(c), c)).collect();

    parsed.sort_by(|a, b| {
        a.0.variants
            .len()
            .cmp(&b.0.variants.len())
            .then_with(|| a.0.variants.cmp(&b.0.variants))
            .then_with(|| a.0.utility.cmp(&b.0.utility))
    });

    parsed.iter().map(|(_, raw)| *raw).collect::<Vec<_>>().join(" ")
}

/// A deliberately heavy call, for measuring the boundary against the main thread.
#[wasm_bindgen]
pub fn count_utilities(input: &str, iterations: u32) -> u32 {
    let mut total = 0u32;
    for _ in 0..iterations {
        for class in input.split_whitespace() {
            if !parse_one(class).variants.is_empty() {
                total = total.wrapping_add(1);
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_variants_from_the_utility() {
        let p = parse_one("md:hover:bg-sky-500");
        assert_eq!(p.variants, vec!["md", "hover"]);
        assert_eq!(p.utility, "bg-sky-500");
    }

    #[test]
    fn a_colon_inside_brackets_is_not_a_variant_separator() {
        let p = parse_one("md:bg-[url(https://x/y)]");
        assert_eq!(p.variants, vec!["md"]);
        assert_eq!(p.utility, "bg-[url(https://x/y)]");
        assert!(p.arbitrary);
    }

    #[test]
    fn sorts_by_variant_count_then_name() {
        let sorted = sort_classes("md:flex bg-red-500 hover:md:p-4 items-center");
        assert_eq!(sorted, "bg-red-500 items-center md:flex hover:md:p-4");
    }
}
