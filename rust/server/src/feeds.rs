//! `/feeds/{format}` as a Rust route handler.
//!
//! A good fit for leaving JavaScript: the work is reading static metadata and
//! serializing it to text. The React version imports 64 MDX modules through the
//! MDX pipeline to recover data that never changes between builds; here that
//! data is a `&'static [Post]` and the handler is string formatting.
//!
//! Takes `http::Request` and returns `http::Response` — the ecosystem types, so
//! this composes with `tower` middleware and `axum` extractors rather than
//! being locked to a bespoke HTTP model.

use next_rs::route::{Body, Request, Response, RouteError, StatusCode};
use next_rs::route;

use crate::posts::{Post, POSTS};

/// Referenced from a binary that links this crate as an rlib.
///
/// Route and island registration happens in life-before-main constructors, and
/// the linker discards object files nothing refers to — so an rlib's routes
/// silently vanish unless something in each module is reachable. This is the
/// anchor for that.
pub fn linked() -> usize {
    POSTS.len()
}

const BASE_URL: &str = "https://tailwindcss.com";
const BLOG_URL: &str = "https://tailwindcss.com/blog";
const FEED_TITLE: &str = "Tailwind CSS Blog";
const FEED_DESCRIPTION: &str = "All the latest Tailwind CSS news, straight from the team.";

#[route(GET, "/feeds/{format}")]
async fn feeds(req: Request<Body>) -> Result<Response<Body>, RouteError> {
    // The format is the last path segment: /feeds/feed.xml
    let path = req.uri().path();
    let format = path.rsplit('/').next().unwrap_or("");

    let (content_type, body) = match format {
        "feed.xml" => ("application/xml; charset=utf-8", rss()),
        "atom.xml" => ("application/xml; charset=utf-8", atom()),
        "feed.json" => ("application/json; charset=utf-8", json()),
        _ => {
            return Ok(Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(b"Not found".to_vec())?)
        }
    };

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("content-type", content_type)
        .body(body.into_bytes())?)
}

fn rss() -> String {
    let mut out = String::with_capacity(64 * 1024);
    out.push_str(r#"<?xml version="1.0" encoding="utf-8"?><rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom"><channel>"#);
    push_tag(&mut out, "title", FEED_TITLE);
    push_tag(&mut out, "description", FEED_DESCRIPTION);
    push_tag(&mut out, "link", BLOG_URL);
    push_tag(&mut out, "language", "en");
    out.push_str(&format!(
        r#"<atom:link href="{BASE_URL}/feeds/feed.xml" rel="self" type="application/rss+xml"/>"#
    ));

    for post in POSTS {
        out.push_str("<item>");
        push_tag(&mut out, "title", post.title);
        push_tag(&mut out, "link", &post_url(post));
        push_tag(&mut out, "guid", &post_url(post));
        push_tag(&mut out, "description", post.description);
        push_tag(&mut out, "pubDate", &to_rfc822(post.date));
        for author in post.authors {
            push_tag(&mut out, "author", author.name);
        }
        out.push_str("</item>");
    }

    out.push_str("</channel></rss>");
    out
}

fn atom() -> String {
    let mut out = String::with_capacity(64 * 1024);
    out.push_str(r#"<?xml version="1.0" encoding="utf-8"?><feed xmlns="http://www.w3.org/2005/Atom">"#);
    push_tag(&mut out, "id", BLOG_URL);
    push_tag(&mut out, "title", FEED_TITLE);
    push_tag(&mut out, "subtitle", FEED_DESCRIPTION);
    // Atom requires `updated`; the newest post is the feed's own timestamp.
    push_tag(&mut out, "updated", POSTS.first().map_or("", |p| p.date));
    out.push_str(&format!(r#"<link rel="alternate" href="{BLOG_URL}"/>"#));
    out.push_str(&format!(r#"<link rel="self" href="{BASE_URL}/feeds/atom.xml"/>"#));

    for post in POSTS {
        out.push_str("<entry>");
        push_tag(&mut out, "id", &post_url(post));
        push_tag(&mut out, "title", post.title);
        push_tag(&mut out, "updated", post.date);
        push_tag(&mut out, "summary", post.description);
        out.push_str(&format!(r#"<link rel="alternate" href="{}"/>"#, escape_xml(&post_url(post))));
        for author in post.authors {
            out.push_str("<author>");
            push_tag(&mut out, "name", author.name);
            if !author.twitter.is_empty() {
                push_tag(&mut out, "uri", &format!("https://twitter.com/{}", author.twitter));
            }
            out.push_str("</author>");
        }
        out.push_str("</entry>");
    }

    out.push_str("</feed>");
    out
}

fn json() -> String {
    let items: Vec<serde_json::Value> = POSTS
        .iter()
        .map(|post| {
            serde_json::json!({
                "id": post_url(post),
                "url": post_url(post),
                "title": post.title,
                "summary": post.description,
                "date_published": post.date,
                "authors": post.authors.iter().map(|a| serde_json::json!({
                    "name": a.name,
                    "url": format!("https://twitter.com/{}", a.twitter),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();

    serde_json::json!({
        "version": "https://jsonfeed.org/version/1.1",
        "title": FEED_TITLE,
        "description": FEED_DESCRIPTION,
        "home_page_url": BLOG_URL,
        "feed_url": format!("{BASE_URL}/feeds/feed.json"),
        "language": "en",
        "items": items,
    })
    .to_string()
}

fn post_url(post: &Post) -> String {
    format!("{BLOG_URL}/{}", post.slug)
}

fn push_tag(out: &mut String, tag: &str, value: &str) {
    out.push('<');
    out.push_str(tag);
    out.push('>');
    out.push_str(&escape_xml(value));
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

/// RSS 2.0 wants RFC 822 dates; the source metadata is ISO 8601.
///
/// Hand-rolled rather than pulling in `chrono`: the input format is fixed and
/// always UTC, so this is a reformat, not date arithmetic.
fn to_rfc822(iso: &str) -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];

    let Some((date, rest)) = iso.split_once('T') else { return iso.to_owned() };
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return iso.to_owned();
    }
    let (Ok(y), Ok(m), Ok(d)) = (
        parts[0].parse::<i64>(),
        parts[1].parse::<u32>(),
        parts[2].parse::<i64>(),
    ) else {
        return iso.to_owned();
    };
    if !(1..=12).contains(&m) {
        return iso.to_owned();
    }

    let time = rest.trim_end_matches('Z').split('.').next().unwrap_or("00:00:00");

    // Days since the epoch, via a civil-date algorithm, only to get the weekday.
    let yy = if m <= 2 { y - 1 } else { y };
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let mp = ((m + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let weekday = DAYS[(days.rem_euclid(7)) as usize];

    format!("{weekday}, {d:02} {} {y} {time} GMT", MONTHS[(m - 1) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc822_dates_match_the_reference_format() {
        // 2024-05-24 was a Friday.
        assert_eq!(to_rfc822("2024-05-24T15:00:00.000Z"), "Fri, 24 May 2024 15:00:00 GMT");
        assert_eq!(to_rfc822("2020-01-01T00:00:00.000Z"), "Wed, 01 Jan 2020 00:00:00 GMT");
    }

    #[test]
    fn feeds_are_well_formed_and_non_empty() {
        assert!(rss().starts_with("<?xml"));
        assert!(rss().ends_with("</rss>"));
        assert!(atom().ends_with("</feed>"));
        let parsed: serde_json::Value = serde_json::from_str(&json()).expect("valid JSON feed");
        assert_eq!(parsed["version"], "https://jsonfeed.org/version/1.1");
    }

    #[test]
    fn xml_special_characters_are_escaped() {
        let out = escape_xml(r#"Tailwind & "friends" <3"#);
        assert!(!out.contains(" & "), "{out}");
        assert!(out.contains("&amp;") && out.contains("&quot;") && out.contains("&lt;"));
    }
}
