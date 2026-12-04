# rumenx-sitemap

[![CI](https://github.com/RumenDamyanov/rust-sitemap/actions/workflows/ci.yml/badge.svg)](https://github.com/RumenDamyanov/rust-sitemap/actions/workflows/ci.yml)
[![CodeQL](https://github.com/RumenDamyanov/rust-sitemap/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/RumenDamyanov/rust-sitemap/actions/workflows/github-code-scanning/codeql)
[![Dependabot](https://github.com/RumenDamyanov/rust-sitemap/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/RumenDamyanov/rust-sitemap/actions/workflows/dependabot/dependabot-updates)
[![codecov](https://codecov.io/gh/RumenDamyanov/rust-sitemap/branch/master/graph/badge.svg)](https://codecov.io/gh/RumenDamyanov/rust-sitemap)
[![crates.io](https://img.shields.io/crates/v/rumenx-sitemap.svg)](https://crates.io/crates/rumenx-sitemap)
[![docs.rs](https://docs.rs/rumenx-sitemap/badge.svg)](https://docs.rs/rumenx-sitemap)

`rumenx-sitemap` builds sitemap documents in Rust. It writes XML, plain text, HTML, and Google News, plus a sitemap index. It checks every URL and priority when you add an item. It does not open sockets and it does not depend on a web framework. Your application writes the HTTP response.

The crate targets Rust 1.85. Guides live in the [project wiki](https://github.com/RumenDamyanov/rust-sitemap/wiki).

## Sitemap family

These packages generate sitemaps. Their call shapes differ, and this README says where.

- [php-sitemap](https://github.com/RumenDamyanov/php-sitemap) — PHP 8.3+, with Laravel and Symfony adapters
- [npm-sitemap](https://github.com/RumenDamyanov/npm-sitemap) — TypeScript for Node.js
- [go-sitemap](https://github.com/RumenDamyanov/go-sitemap) — Go module
- [rust-sitemap](https://github.com/RumenDamyanov/rust-sitemap) — this crate

## Differences from the other sitemap packages

- Priority is `Option<f64>`. `None` omits `<priority>`. `Some(0.0)` writes `0.0`. The Go package treats `0` as unset and omits it.
- Every location must be an absolute `http` or `https` URL. PHP and npm can resolve a relative path against a base URL. This crate rejects relative URLs.
- Validation runs on `add` and `add_item`. A bad URL or a priority outside `0.0..=1.0` returns `Error` and does not change the sitemap.
- One file holds at most 50,000 URLs unless you set a lower limit with `Sitemap::try_with_max_urls`.
- Version 0.1 writes XML, TXT, HTML, Google News, and a sitemap index. Images, videos, translations (`xhtml:link` with `hreflang`), and alternates (`xhtml:link` with `media`) are included.
- RSS, ROR RDF, mobile sitemaps, and JSON sitemaps are not in 0.1.
- There is no Laravel, Symfony, Axum, or Gin adapter. The caller owns the response.

## Rust crates

These crates build documents. Each one has its own API.

- [rust-feed](https://github.com/RumenDamyanov/rust-feed) — RSS 2.0, Atom 1.0, and JSON Feed 1.1
- [rust-calendar](https://github.com/RumenDamyanov/rust-calendar) — iCalendar events
- [rust-vcard](https://github.com/RumenDamyanov/rust-vcard) — vCard 3.0 and 4.0
- [rust-seo](https://github.com/RumenDamyanov/rust-seo) — meta tags, JSON-LD, and a deterministic score
- [rust-geolocation](https://github.com/RumenDamyanov/rust-geolocation) — Cloudflare country headers and language choice
- [rust-chatbot](https://github.com/RumenDamyanov/rust-chatbot) — conversation state and a model trait

These PHP packages are separate projects:

- [php-calendar](https://github.com/RumenDamyanov/php-calendar)
- [php-chatbot](https://github.com/RumenDamyanov/php-chatbot)
- [php-feed](https://github.com/RumenDamyanov/php-feed)
- [php-geolocation](https://github.com/RumenDamyanov/php-geolocation)
- [php-seo](https://github.com/RumenDamyanov/php-seo)
- [php-vcard](https://github.com/RumenDamyanov/php-vcard)

## Install

```toml
[dependencies]
rumenx-sitemap = "0.1.0-beta.1"
```

## XML sitemap

```rust
use chrono::Utc;
use rumenx_sitemap::{ChangeFreq, Sitemap};

let mut sitemap = Sitemap::new();
sitemap
    .add(
        "https://example.com/",
        Some(Utc::now()),
        Some(1.0),
        Some(ChangeFreq::Daily),
    )
    .unwrap();
sitemap
    .add("https://example.com/about", None, Some(0.0), None)
    .unwrap();

let xml = sitemap.to_xml();
let text = sitemap.to_txt();
let html = sitemap.to_html();
```

`Some(0.0)` is present in the XML as `<priority>0.0</priority>`.

## Images, video, and languages

```rust
use rumenx_sitemap::{Alternate, Image, Item, Sitemap, Translation, Video};

let mut item = Item::new("https://example.com/products");
item.title = Some("Products".to_owned());
item.images.push(Image {
    url: "https://example.com/img/hero.jpg".to_owned(),
    title: Some("Hero".to_owned()),
    caption: None,
});
item.videos.push(Video {
    thumbnail_url: "https://example.com/thumb.jpg".to_owned(),
    title: "Clip".to_owned(),
    description: "A short clip".to_owned(),
    content_url: Some("https://example.com/clip.mp4".to_owned()),
    player_url: None,
    duration: Some(90),
});
item.translations.push(Translation {
    language: "fr".to_owned(),
    url: "https://example.com/fr/products".to_owned(),
});
item.alternates.push(Alternate {
    url: "https://m.example.com/products".to_owned(),
    media: Some("only screen and (max-width: 640px)".to_owned()),
});

let mut sitemap = Sitemap::new();
sitemap.add_item(item).unwrap();
let xml = sitemap.to_xml();
```

## Google News

```rust
use chrono::Utc;
use rumenx_sitemap::{GoogleNews, Item, Sitemap};

let mut item = Item::new("https://example.com/news/launch");
item.news = Some(GoogleNews {
    site_name: "Example News".to_owned(),
    language: "en".to_owned(),
    publication_date: Utc::now(),
    title: "Launch".to_owned(),
    keywords: Some("launch,shop".to_owned()),
});

let mut sitemap = Sitemap::new();
sitemap.add_item(item).unwrap();
let news = sitemap.to_google_news();
```

`to_google_news` skips URLs that have no news metadata. `to_xml` still includes a news block on those URLs when you ask for the standard sitemap.

## Sitemap index

```rust
use chrono::Utc;
use rumenx_sitemap::SitemapIndex;

let mut index = SitemapIndex::new();
index
    .add("https://example.com/sitemap-pages.xml", Some(Utc::now()))
    .unwrap();
let xml = index.to_xml();
```

## Development

```bash
make quality
make coverage
```

`make quality` checks formatting, runs Clippy with warnings denied, and runs the tests. Coverage uses `cargo-tarpaulin`. `make audit` uses `cargo-audit`.

Publishing happens from a GitHub Release. The tag is `v0.1.0-beta.1` or `0.1.0-beta.1`, and the version after an optional `v` must match `Cargo.toml`. A bare tag push does not publish the crate. If the release was saved as a pre-release and the workflow did not start, open Actions, choose **Publish to crates.io**, and run it with that tag.

## License

MIT. See [LICENSE.md](LICENSE.md).
