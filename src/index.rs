use chrono::{DateTime, Utc};

use crate::error::Error;
use crate::model::validate_absolute_url;
use crate::render::{escape, format_time};

/// A sitemap index that points at other sitemap files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SitemapIndex {
    entries: Vec<IndexEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct IndexEntry {
    loc: String,
    lastmod: Option<DateTime<Utc>>,
}

impl Default for SitemapIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl SitemapIndex {
    /// Create an empty index.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Number of sitemap files in the index.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the index contains no sitemap files.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Add a sitemap file URL.
    ///
    /// `loc` must be an absolute `http` or `https` URL.
    pub fn add(
        &mut self,
        loc: impl Into<String>,
        lastmod: Option<DateTime<Utc>>,
    ) -> Result<&mut Self, Error> {
        let loc = loc.into();
        validate_absolute_url(&loc, "sitemap URL")?;
        self.entries.push(IndexEntry { loc, lastmod });
        Ok(self)
    }

    /// Render the sitemap index XML.
    pub fn to_xml(&self) -> String {
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
        );
        for entry in &self.entries {
            out.push_str("  <sitemap>\n    <loc>");
            out.push_str(&escape(&entry.loc));
            out.push_str("</loc>\n");
            if let Some(lastmod) = entry.lastmod {
                out.push_str("    <lastmod>");
                out.push_str(&format_time(lastmod));
                out.push_str("</lastmod>\n");
            }
            out.push_str("  </sitemap>\n");
        }
        out.push_str("</sitemapindex>\n");
        out
    }
}
