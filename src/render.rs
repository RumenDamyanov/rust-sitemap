use chrono::{DateTime, Utc};

use crate::model::{Item, Sitemap};

const SITEMAP_NS: &str = "http://www.sitemaps.org/schemas/sitemap/0.9";
const IMAGE_NS: &str = "http://www.google.com/schemas/sitemap-image/1.1";
const VIDEO_NS: &str = "http://www.google.com/schemas/sitemap-video/1.1";
const NEWS_NS: &str = "http://www.google.com/schemas/sitemap-news/0.9";
const XHTML_NS: &str = "http://www.w3.org/1999/xhtml";

impl Sitemap {
    /// Render a standard XML sitemap.
    pub fn to_xml(&self) -> String {
        let mut out = xml_header();
        out.push_str("<urlset xmlns=\"");
        out.push_str(SITEMAP_NS);
        out.push('"');
        if self.items().iter().any(|item| !item.images.is_empty()) {
            out.push_str(" xmlns:image=\"");
            out.push_str(IMAGE_NS);
            out.push('"');
        }
        if self.items().iter().any(|item| !item.videos.is_empty()) {
            out.push_str(" xmlns:video=\"");
            out.push_str(VIDEO_NS);
            out.push('"');
        }
        if self.items().iter().any(|item| item.news.is_some()) {
            out.push_str(" xmlns:news=\"");
            out.push_str(NEWS_NS);
            out.push('"');
        }
        if self
            .items()
            .iter()
            .any(|item| !item.translations.is_empty() || !item.alternates.is_empty())
        {
            out.push_str(" xmlns:xhtml=\"");
            out.push_str(XHTML_NS);
            out.push('"');
        }
        out.push_str(">\n");
        for item in self.items() {
            write_url(&mut out, item);
        }
        out.push_str("</urlset>\n");
        out
    }

    /// Render one absolute URL per line.
    pub fn to_txt(&self) -> String {
        let mut out = String::new();
        for item in self.items() {
            out.push_str(&item.loc);
            out.push('\n');
        }
        out
    }

    /// Render an HTML page that lists the URLs.
    pub fn to_html(&self) -> String {
        let mut out = String::from(
            "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>Sitemap</title>\n</head>\n<body>\n<h1>Sitemap</h1>\n<p>",
        );
        out.push_str(&self.len().to_string());
        out.push_str(" URLs</p>\n<ul>\n");
        for item in self.items() {
            out.push_str("<li><a href=\"");
            out.push_str(&escape(&item.loc));
            out.push_str("\">");
            out.push_str(&escape(item.title.as_deref().unwrap_or(&item.loc)));
            out.push_str("</a>");
            write_html_meta(&mut out, item);
            out.push_str("</li>\n");
        }
        out.push_str("</ul>\n</body>\n</html>\n");
        out
    }

    /// Render a Google News sitemap.
    ///
    /// URLs without news metadata are omitted.
    pub fn to_google_news(&self) -> String {
        let mut out = xml_header();
        out.push_str("<urlset xmlns=\"");
        out.push_str(SITEMAP_NS);
        out.push_str("\" xmlns:news=\"");
        out.push_str(NEWS_NS);
        out.push_str("\">\n");
        for item in self.items() {
            let Some(news) = &item.news else {
                continue;
            };
            out.push_str("  <url>\n    <loc>");
            out.push_str(&escape(&item.loc));
            out.push_str("</loc>\n    <news:news>\n      <news:publication>\n        <news:name>");
            out.push_str(&escape(&news.site_name));
            out.push_str("</news:name>\n        <news:language>");
            out.push_str(&escape(&news.language));
            out.push_str(
                "</news:language>\n      </news:publication>\n      <news:publication_date>",
            );
            out.push_str(&format_time(news.publication_date));
            out.push_str("</news:publication_date>\n      <news:title>");
            out.push_str(&escape(&news.title));
            out.push_str("</news:title>\n");
            if let Some(keywords) = &news.keywords {
                out.push_str("      <news:keywords>");
                out.push_str(&escape(keywords));
                out.push_str("</news:keywords>\n");
            }
            out.push_str("    </news:news>\n  </url>\n");
        }
        out.push_str("</urlset>\n");
        out
    }
}

fn write_url(out: &mut String, item: &Item) {
    out.push_str("  <url>\n    <loc>");
    out.push_str(&escape(&item.loc));
    out.push_str("</loc>\n");
    if let Some(lastmod) = item.lastmod {
        out.push_str("    <lastmod>");
        out.push_str(&format_time(lastmod));
        out.push_str("</lastmod>\n");
    }
    if let Some(freq) = item.changefreq {
        out.push_str("    <changefreq>");
        out.push_str(freq.as_str());
        out.push_str("</changefreq>\n");
    }
    if let Some(priority) = item.priority {
        out.push_str("    <priority>");
        out.push_str(&format_priority(priority));
        out.push_str("</priority>\n");
    }
    for image in &item.images {
        out.push_str("    <image:image>\n      <image:loc>");
        out.push_str(&escape(&image.url));
        out.push_str("</image:loc>\n");
        if let Some(title) = &image.title {
            out.push_str("      <image:title>");
            out.push_str(&escape(title));
            out.push_str("</image:title>\n");
        }
        if let Some(caption) = &image.caption {
            out.push_str("      <image:caption>");
            out.push_str(&escape(caption));
            out.push_str("</image:caption>\n");
        }
        out.push_str("    </image:image>\n");
    }
    for video in &item.videos {
        out.push_str("    <video:video>\n      <video:thumbnail_loc>");
        out.push_str(&escape(&video.thumbnail_url));
        out.push_str("</video:thumbnail_loc>\n      <video:title>");
        out.push_str(&escape(&video.title));
        out.push_str("</video:title>\n      <video:description>");
        out.push_str(&escape(&video.description));
        out.push_str("</video:description>\n");
        if let Some(url) = &video.content_url {
            out.push_str("      <video:content_loc>");
            out.push_str(&escape(url));
            out.push_str("</video:content_loc>\n");
        }
        if let Some(url) = &video.player_url {
            out.push_str("      <video:player_loc>");
            out.push_str(&escape(url));
            out.push_str("</video:player_loc>\n");
        }
        if let Some(duration) = video.duration.filter(|seconds| *seconds > 0) {
            out.push_str("      <video:duration>");
            out.push_str(&duration.to_string());
            out.push_str("</video:duration>\n");
        }
        out.push_str("    </video:video>\n");
    }
    if let Some(news) = &item.news {
        out.push_str("    <news:news>\n      <news:publication>\n        <news:name>");
        out.push_str(&escape(&news.site_name));
        out.push_str("</news:name>\n        <news:language>");
        out.push_str(&escape(&news.language));
        out.push_str("</news:language>\n      </news:publication>\n      <news:publication_date>");
        out.push_str(&format_time(news.publication_date));
        out.push_str("</news:publication_date>\n      <news:title>");
        out.push_str(&escape(&news.title));
        out.push_str("</news:title>\n");
        if let Some(keywords) = &news.keywords {
            out.push_str("      <news:keywords>");
            out.push_str(&escape(keywords));
            out.push_str("</news:keywords>\n");
        }
        out.push_str("    </news:news>\n");
    }
    for translation in &item.translations {
        write_xhtml_link(out, Some(&translation.language), None, &translation.url);
    }
    for alternate in &item.alternates {
        write_xhtml_link(out, None, alternate.media.as_deref(), &alternate.url);
    }
    out.push_str("  </url>\n");
}

fn write_xhtml_link(out: &mut String, hreflang: Option<&str>, media: Option<&str>, href: &str) {
    out.push_str("    <xhtml:link rel=\"alternate\"");
    if let Some(language) = hreflang {
        out.push_str(" hreflang=\"");
        out.push_str(&escape(language));
        out.push('"');
    }
    if let Some(media) = media {
        out.push_str(" media=\"");
        out.push_str(&escape(media));
        out.push('"');
    }
    out.push_str(" href=\"");
    out.push_str(&escape(href));
    out.push_str("\"/>\n");
}

fn write_html_meta(out: &mut String, item: &Item) {
    if item.lastmod.is_none() && item.changefreq.is_none() && item.priority.is_none() {
        return;
    }
    out.push_str("<p>");
    let mut wrote = false;
    if let Some(lastmod) = item.lastmod {
        out.push_str("Last modified ");
        out.push_str(&escape(&format_time(lastmod)));
        wrote = true;
    }
    if let Some(freq) = item.changefreq {
        if wrote {
            out.push_str(". ");
        }
        out.push_str("Change frequency ");
        out.push_str(freq.as_str());
        wrote = true;
    }
    if let Some(priority) = item.priority {
        if wrote {
            out.push_str(". ");
        }
        out.push_str("Priority ");
        out.push_str(&format_priority(priority));
    }
    out.push_str("</p>");
}

pub(crate) fn format_time(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

pub(crate) fn format_priority(priority: f64) -> String {
    format!("{priority:.1}")
}

pub(crate) fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn xml_header() -> String {
    String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n")
}
