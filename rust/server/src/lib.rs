//! The tailwindcss.com homepage, as Rust server islands.
//!
//! Each section that is mostly markup-over-data is an island: the HTML is
//! assembled in Rust and never becomes React elements, so none of it costs
//! client JavaScript. The genuinely interactive parts — the search button, the
//! animated editor, the live class-name demo — stay React, and are pulled in
//! through slots.
//!
//! Note where the props for those slots come from: `hero` computes
//! `HeroCtaProps` and the fill receives it. That is only possible because Rust
//! renders first and emits slot descriptors *with* props.

pub mod feeds;
pub mod icons;
pub mod posts;
pub mod images;

use maud::{html, Markup, PreEscaped};
use next_rs::island;

use app_shared::{
    DemoProps, Feature, FeatureGridProps, HeroCtaProps, HeroProps, PartnersProps, ShowcaseProps,
};

// Plants the N-API entry points in this cdylib. Absent when the crate is
// linked into the edge binary, which has no Node runtime to register with.
#[cfg(feature = "napi-addon")]
next_napi::register!();

/// The annotation strip above/below a heading, e.g. `text-8xl tracking-tighter`.
fn annotation(text: &str, height: &str) -> Markup {
    html! {
        div aria-hidden="true"
            class=(format!("flex {height} items-end px-2 font-mono text-xs/6 whitespace-pre text-black/20 max-sm:px-4 dark:text-white/25")) {
            (text)
        }
    }
}

fn grid_container(inner: Markup) -> Markup {
    html! {
        div class="relative mx-auto w-full max-w-(--breakpoint-2xl) px-2 max-sm:px-4" { (inner) }
    }
}

#[island]
#[slot(name = "cta", props = HeroCtaProps)]
async fn hero(props: HeroProps) -> Markup {
    // Stand-in for something the server genuinely knows and the client does not.
    let star_count: u32 = 88_400;

    html! {
        div {
            (annotation("text-8xl text-gray-950 tracking-tighter text-balance", "h-16 sm:h-24"))

            (grid_container(html! {
                h1 class="px-2 text-4xl tracking-tighter text-balance max-lg:font-medium max-sm:px-4 sm:text-5xl lg:text-6xl xl:text-8xl" {
                    (props.headline)
                }
            }))

            (annotation("text-lg text-gray-950 font-medium", "h-6 sm:h-10"))

            (grid_container(html! {
                p class="max-w-(--breakpoint-md) px-2 text-lg/7 font-medium text-gray-600 max-sm:px-4 dark:text-gray-400" {
                    (props.subhead) " "
                    @for (i, utility) in props.utilities.iter().enumerate() {
                        @if i > 0 { ", " }
                        span class="font-mono text-[1.0625rem] text-sky-500 dark:text-sky-400" { (utility) }
                    }
                    " that can be composed to build any design, directly in your markup."
                }
            }))

            // The interactive call-to-action is React. Rust decides where it
            // goes and what data it starts from.
            (grid_container(html! {
                div class="mt-10 px-2 max-sm:px-4" {
                    (slot!("cta", HeroCtaProps { docs_href: "/docs/installation".into(), star_count }))
                }
            }))
        }
    }
}

/// Mirrors the React `PartnersSection`: eyebrow, heading, copy, CTA, logos.
#[island]
async fn partners(props: PartnersProps) -> Markup {
    html! {
        div {
            div aria-hidden="true"
                class="flex h-6 items-end px-2 font-mono text-xs/6 whitespace-pre text-black/20 max-sm:px-4 sm:h-10 dark:text-white/25" {
                "text-base text-gray-950"
            }
            (grid_container(html! {
                h2 class="px-2 font-mono text-xs/6 font-medium tracking-widest text-gray-600 uppercase max-sm:px-4 dark:text-gray-400" {
                    "Sponsors"
                }
            }))
            (grid_container(html! {
                p class="mt-2 px-2 text-[2.5rem]/10 font-medium tracking-tighter text-balance max-sm:px-4" {
                    "Supported by the best."
                }
            }))
            (grid_container(html! {
                p class="mt-6 max-w-(--breakpoint-md) px-2 text-base/7 text-gray-600 max-sm:px-4 dark:text-gray-400" {
                    "Tailwind is supported by incredible partners and sponsors who make it possible "
                    "for a team of talented designers and engineers to maintain the framework full-time."
                }
            }))
            (grid_container(html! {
                div class="mt-6 px-2 max-sm:px-4" {
                    a href="/partners"
                      class="text-sm/7 font-medium text-gray-950 underline underline-offset-4 dark:text-white" {
                        "Become a sponsor"
                    }
                }
            }))
            (grid_container(html! {
                ul class="mt-10 grid grid-cols-2 gap-x-8 gap-y-6 px-2 max-sm:px-4 sm:grid-cols-3 lg:grid-cols-5" {
                    @for sponsor in &props.sponsors {
                        li {
                            a href=(sponsor.href)
                              class="flex items-center gap-2 text-sm/6 font-medium text-gray-700 hover:text-gray-950 dark:text-gray-400 dark:hover:text-white" {
                                span class="inline-block size-2 rounded-full bg-sky-400" {}
                                (sponsor.name)
                            }
                        }
                    }
                }
            }))
        }
    }
}

#[island]
#[slot(name = "demo", props = DemoProps)]
async fn feature_grid(props: FeatureGridProps) -> Markup {
    // Derived on the server so the client island starts with the answer rather
    // than computing it during hydration.
    let classes: Vec<String> = props
        .features
        .iter()
        .map(|f| f.title.to_lowercase().replace(' ', "-"))
        .collect();

    html! {
        section class="px-2 max-sm:px-4" {
            h2 class="font-mono text-xs/6 font-medium tracking-widest text-gray-500 uppercase dark:text-gray-400" {
                (props.eyebrow)
            }
            p class="mt-4 max-w-(--breakpoint-md) text-3xl tracking-tighter text-balance sm:text-4xl" {
                (props.heading)
            }

            div class="mt-12 grid gap-x-8 gap-y-10 sm:grid-cols-2 lg:grid-cols-3" {
                @for feature in &props.features {
                    div {
                        h3 class="text-base/7 font-semibold text-gray-950 dark:text-white" { (feature.title) }
                        p class="mt-2 text-sm/6 text-gray-600 dark:text-gray-400" { (feature.body) }
                    }
                }
            }

            div class="mt-16" {
                (slot!("demo", DemoProps {
                    classes,
                    example_html: "<div class=\"flex items-center gap-4\">…</div>".into(),
                }))
            }
        }
    }
}

#[island]
async fn showcase(props: ShowcaseProps) -> Markup {
    html! {
        section class="px-2 max-sm:px-4" {
            h2 class="max-w-(--breakpoint-md) text-3xl tracking-tighter text-balance sm:text-4xl" {
                (props.heading)
            }
            p class="mt-4 max-w-(--breakpoint-md) text-base/7 text-gray-600 dark:text-gray-400" {
                (props.blurb)
            }
            div class="mt-12 grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4" {
                @for src in &props.images {
                    div class="overflow-hidden rounded-xl bg-gray-950/5 ring-1 ring-gray-950/5 dark:bg-white/10 dark:ring-white/10" {
                        img src=(src) alt="" loading="lazy" decoding="async"
                            class="aspect-4/3 w-full object-cover";
                    }
                }
            }
        }
    }
}

/// The footer sitemap: pure data-to-markup, the clearest case for an island.
///
/// Mirrors `FooterSitemap` in the React app link for link, so the two homepages
/// are comparable.
#[island]
async fn footer_sitemap() -> Markup {
    const COLUMNS: &[(&str, &[(&str, &str)])] = &[
        ("Tailwind CSS", &[
            ("Documentation", "/docs"),
            ("Playground", "https://play.tailwindcss.com/"),
            ("Blog", "/blog"),
            ("Showcase", "/showcase"),
            ("Sponsor", "/partners"),
        ]),
        ("Resources", &[
            ("Refactoring UI", "https://www.refactoringui.com"),
            ("Headless UI", "https://headlessui.com"),
            ("Heroicons", "https://heroicons.com"),
            ("Hero Patterns", "https://heropatterns.com"),
            ("Tailwind Plus", "/plus?ref=footer"),
            ("UI Blocks", "/plus/ui-blocks?ref=footer"),
            ("Templates", "/plus/templates?ref=footer"),
            ("UI Kit", "/plus/ui-kit?ref=footer"),
        ]),
        ("Community", &[
            ("GitHub", "https://github.com/tailwindlabs/tailwindcss"),
            ("Discord", "/partners#insiders"),
            ("X", "https://x.com/tailwindcss"),
        ]),
    ];

    html! {
        div class="grid grid-cols-2 gap-y-12 px-2 py-12 sm:grid-cols-3 max-sm:px-4" {
            @for (heading, links) in COLUMNS {
                div {
                    h3 class="font-mono text-xs/6 font-medium tracking-widest text-gray-500 uppercase dark:text-gray-400" {
                        (heading)
                    }
                    ul class="mt-6 flex flex-col gap-4" {
                        @for (label, href) in *links {
                            li class="text-sm/6" {
                                a href=(*href) class="text-gray-700 hover:text-gray-950 dark:text-gray-400 dark:hover:text-white" {
                                    (*label)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Escape hatch used by the showcase island for pre-rendered SVG.
#[allow(dead_code)]
fn raw(html: &str) -> Markup {
    PreEscaped(html.to_owned())
}

/// `BuildAnythingSection` — the customer logo wall.
///
/// This is the section that "resisted" moving to Rust: 14 logos rendered by
/// `next/image`, whose optimized URLs come from the bundler's static-import
/// rewrite. With build-time image metadata (`images.rs`) and `next_rs::image`
/// reproducing the URL contract, it renders here instead — same optimizer, same
/// cache entries, same bytes on the wire.
#[island]
async fn build_anything() -> Markup {
    use next_rs::image::{ImageProps, Img, Sizing};
    use images as img;

    /// (class on the column, logos as (image, alt, host, href, css width))
    type Logo = (Img, &'static str, &'static str, &'static str, u32);
    const COLUMNS: &[(&str, &[Logo])] = &[
        ("hidden flex-col gap-2 lg:flex", &[
            (img::OPENAI, "OpenAI", "openai.com", "https://openai.com/", 303),
            (img::OPAL, "Opal", "opalcamera.com", "https://opalcamera.com/", 303),
            (img::FEASTABLES, "Feastables", "feastables.com", "https://feastables.com/", 303),
        ]),
        ("flex flex-col gap-2", &[
            (img::GUMROAD, "Gumroad", "gumroad.com", "https://gumroad.com/", 200),
            (img::SKIMS, "Skims", "skims.com", "https://skims.com/", 200),
            (img::REDDIT, "Reddit", "reddit.com", "https://reddit.com/", 200),
        ]),
        ("hidden flex-col gap-2 sm:flex", &[
            (img::RIVIAN, "Rivian", "rivian.com", "https://rivian.com/", 500),
            (img::SHOPIFY, "Shopify", "shopify.com", "https://shopify.com/", 500),
            (img::CLERK, "Clerk", "clerk.dev", "https://clerk.dev/", 500),
        ]),
        ("hidden flex-col gap-2 xl:flex", &[
            (img::VERGE, "The Verge", "theverge.com", "https://www.theverge.com/", 200),
            (img::GOOGLEIO, "Google IO", "io.google", "https://io.google/", 200),
            (img::TED, "TED Talks", "ted.com", "https://ted.com/", 200),
        ]),
        ("flex flex-col gap-2", &[
            (img::POOLSIDE, "Poolside", "poolside.ai", "https://poolside.ai/", 293),
            (img::MIDJOURNEY, "Midjourney", "midjourney.com", "https://midjourney.com/", 293),
            (img::NASA, "NASA/JPL", "jpl.nasa.gov", "https://www.jpl.nasa.gov/", 293),
        ]),
    ];

    html! {
        div class="relative max-w-full" {
            div aria-hidden="true"
                class="h-6 max-w-screen items-end px-2 font-mono text-xs/6 whitespace-pre text-black/20 max-sm:px-4 2xl:flex dark:text-white/25" {
                "text-4xl text-gray-950 tracking-tighter"
            }
            (grid_container(html! {
                p class="px-2 font-mono text-xs/6 font-medium tracking-widest text-fuchsia-500 uppercase max-sm:px-4 dark:text-fuchsia-400" {
                    "Tailwind in the wild"
                }
            }))
            (grid_container(html! {
                h2 class="max-w-lg px-2 text-[2.5rem]/10 font-medium tracking-tighter text-balance max-sm:px-4" {
                    "Build whatever you want, without touching your CSS file."
                }
            }))
            div class="flex h-6 items-end px-2 font-mono text-xs/6 whitespace-pre text-black/20 max-sm:px-4 sm:h-10 dark:text-white/25" {
                "text-base text-gray-950"
            }
            (grid_container(html! {
                p class="max-w-(--breakpoint-md) px-2 text-base/7 text-gray-600 max-sm:px-4 dark:text-gray-400" {
                    "Because Tailwind is so low-level, it never encourages you to design the same "
                    "site twice. Some of your favorite sites are built with Tailwind, and you "
                    "probably had no idea."
                }
            }))
            (grid_container(html! {
                div class="mt-10 flex h-full flex-row gap-2 overflow-hidden px-2 max-sm:px-4" {
                    @for (column_class, logos) in COLUMNS {
                        div class=(*column_class) {
                            @for (image, alt, host, href, width) in *logos {
                                a href=(*href) rel="noreferrer" target="_blank"
                                  class="group relative opacity-75 transition-opacity hover:opacity-100" {
                                    div class="absolute top-1/2 left-1/2 z-10 hidden -translate-1/2 transform flex-row items-center gap-[calc(1rem/16*7)] rounded-full border border-gray-950 bg-gray-950/90 py-0.5 pr-2 pb-1 pl-3 text-center font-mono text-sm/6 font-medium text-white opacity-0 inset-ring inset-ring-white/10 transition-opacity group-hover:flex group-hover:opacity-100" {
                                        (*host)
                                    }
                                    // Same `/_next/image?...` URLs React would emit.
                                    (maud::PreEscaped(next_rs::image::render(image, &ImageProps {
                                        alt,
                                        class: None,
                                        sizing: Sizing::Fixed {
                                            width: *width,
                                            height: (*width as u64 * image.height as u64 / image.width.max(1) as u64) as u32,
                                        },
                                        ..Default::default()
                                    })))
                                }
                            }
                        }
                    }
                }
            }))
        }
    }
}

/// `ExplainerSection` — "Ship faster and smaller."
///
/// The whole header is markup over constants, so it lives in Rust. The animated
/// editor/terminal demo underneath is genuinely interactive and stays React,
/// pulled in through the `demo` slot.
/// Header only: the animated demo underneath is a Server Component whose
/// children run Tailwind at render time, so it cannot cross into a slot as an
/// island. It renders as a React sibling instead.
#[island]
async fn explainer() -> Markup {
    html! {
        div class="relative max-w-full" {
            div aria-hidden="true"
                class="hidden h-4 items-end px-2 font-mono text-xs/6 whitespace-pre text-black/20 max-sm:px-4 2xl:visible 2xl:flex dark:text-white/25" {
                "text-4xl text-gray-950 tracking-tighter text-balance"
            }

            (grid_container(html! {
                p class="px-2 font-mono text-xs/6 font-medium tracking-widest text-sky-500 uppercase max-sm:px-4 dark:text-sky-400" {
                    "How it works"
                }
            }))

            (grid_container(html! {
                h2 class="mt-4 px-2 text-[2.5rem]/10 font-medium tracking-tighter max-sm:px-4 2xl:mt-0" {
                    "Ship faster and smaller."
                }
            }))

            div class="flex h-6 items-end px-2 font-mono text-xs/6 whitespace-pre text-black/20 max-sm:px-4 sm:h-10 dark:text-white/25" {
                "text-base text-gray-950"
            }

            (grid_container(html! {
                p class="max-w-(--breakpoint-md) px-2 text-base/7 text-gray-600 max-sm:px-4 dark:text-gray-400" {
                    "Tailwind automatically removes all unused CSS when building for production, "
                    "which means your final CSS bundle is the smallest it could possibly be. In "
                    "fact, most Tailwind projects ship less than 10kB of CSS to the client."
                }
            }))

        }
    }
}

/// `WhyTailwindCssSection` — "Built for the modern web."
///
/// Heading and copy only. The bento grid below interleaves static cells with
/// five interactive demos and several async Server Components, so it stays
/// React and renders as a sibling.
#[island]
async fn why_tailwind() -> Markup {
    html! {
        div class="relative max-w-full" {
            div aria-hidden="true"
                class="hidden h-4 items-end px-2 font-mono text-xs/6 whitespace-pre text-black/20 max-sm:px-4 2xl:visible 2xl:flex dark:text-white/25" {
                "text-4xl text-gray-950 tracking-tighter text-balance"
            }

            (grid_container(html! {
                p class="px-2 font-mono text-xs/6 font-medium tracking-widest text-pink-500 uppercase max-sm:px-4 dark:text-pink-400" {
                    "Why Tailwind CSS?"
                }
            }))

            (grid_container(html! {
                h2 class="max-w-lg px-2 text-[2.5rem]/10 font-medium tracking-tighter text-balance max-sm:px-4 2xl:mt-0" {
                    "Built for the modern web."
                }
            }))

            div aria-hidden="true"
                class="flex h-6 items-end px-2 font-mono text-xs/6 whitespace-pre text-black/20 max-sm:px-4 sm:h-10 dark:text-white/25" {
                "text-base text-gray-950"
            }

            (grid_container(html! {
                p class="max-w-(--breakpoint-md) px-2 text-base/7 text-gray-600 max-sm:px-4 dark:text-gray-400" {
                    "Tailwind is unapologetically modern, and takes advantage of all the latest and "
                    "greatest CSS features to make the developer experience as enjoyable as possible."
                }
            }))
        }
    }
}
