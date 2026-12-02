#![deny(missing_docs)]

//! Framework-agnostic sitemap generator.
//!
//! `rumenx-sitemap` builds XML, plain text, HTML, and Google News sitemaps.
//! Every `add` checks the URL and the priority. The crate does not open a
//! network connection and does not depend on a web framework.

mod error;
mod index;
mod model;
mod render;

pub use chrono::{DateTime, Utc};
pub use error::Error;
pub use index::SitemapIndex;
pub use model::{
    Alternate, ChangeFreq, GoogleNews, Image, Item, MAX_URLS, Sitemap, Translation, Video,
};

#[cfg(test)]
mod tests;
