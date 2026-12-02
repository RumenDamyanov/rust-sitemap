use chrono::{DateTime, Utc};
use url::Url;

use crate::error::Error;

/// Default maximum number of URLs in one sitemap file.
pub const MAX_URLS: usize = 50_000;

/// How frequently a page is likely to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeFreq {
    /// The page changes on every access.
    Always,
    /// The page changes hourly.
    Hourly,
    /// The page changes daily.
    Daily,
    /// The page changes weekly.
    Weekly,
    /// The page changes monthly.
    Monthly,
    /// The page changes yearly.
    Yearly,
    /// The page is archived.
    Never,
}

impl ChangeFreq {
    /// The sitemap protocol value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Hourly => "hourly",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
            Self::Never => "never",
        }
    }
}

/// An image attached to a URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// Absolute image URL.
    pub url: String,
    /// Optional image title.
    pub title: Option<String>,
    /// Optional image caption.
    pub caption: Option<String>,
}

/// A video attached to a URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Video {
    /// Absolute thumbnail URL.
    pub thumbnail_url: String,
    /// Video title.
    pub title: String,
    /// Video description.
    pub description: String,
    /// Optional media file URL.
    pub content_url: Option<String>,
    /// Optional player URL.
    pub player_url: Option<String>,
    /// Duration in seconds, when known.
    pub duration: Option<u32>,
}

/// A translated version of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translation {
    /// Language code, such as `en` or `fr`.
    pub language: String,
    /// Absolute URL of that language version.
    pub url: String,
}

/// An alternate version of a page, such as a mobile or print URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alternate {
    /// Absolute URL of the alternate.
    pub url: String,
    /// Optional media query.
    pub media: Option<String>,
}

/// Google News metadata for one article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleNews {
    /// Publication name.
    pub site_name: String,
    /// Publication language.
    pub language: String,
    /// Article publication time.
    pub publication_date: DateTime<Utc>,
    /// Article title.
    pub title: String,
    /// Optional comma-separated keywords.
    pub keywords: Option<String>,
}

/// One URL in a sitemap.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Absolute page URL.
    pub loc: String,
    /// Last modification time.
    pub lastmod: Option<DateTime<Utc>>,
    /// Expected change frequency.
    pub changefreq: Option<ChangeFreq>,
    /// Priority from 0.0 through 1.0. `None` omits the field.
    pub priority: Option<f64>,
    /// Optional page title used by the HTML renderer.
    pub title: Option<String>,
    /// Images associated with the page.
    pub images: Vec<Image>,
    /// Videos associated with the page.
    pub videos: Vec<Video>,
    /// Translated versions of the page.
    pub translations: Vec<Translation>,
    /// Alternate versions of the page.
    pub alternates: Vec<Alternate>,
    /// Google News metadata, when this URL is a news article.
    pub news: Option<GoogleNews>,
}

impl Item {
    /// Create an item with only a location. Other fields stay empty.
    pub fn new(loc: impl Into<String>) -> Self {
        Self {
            loc: loc.into(),
            lastmod: None,
            changefreq: None,
            priority: None,
            title: None,
            images: Vec::new(),
            videos: Vec::new(),
            translations: Vec::new(),
            alternates: Vec::new(),
            news: None,
        }
    }
}

/// A sitemap document.
#[derive(Debug, Clone, PartialEq)]
pub struct Sitemap {
    items: Vec<Item>,
    max_urls: usize,
}

impl Default for Sitemap {
    fn default() -> Self {
        Self::new()
    }
}

impl Sitemap {
    /// Create an empty sitemap that accepts up to [`MAX_URLS`] URLs.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            max_urls: MAX_URLS,
        }
    }

    /// Create an empty sitemap with a custom URL limit.
    ///
    /// `max_urls` must be at least 1.
    pub fn try_with_max_urls(max_urls: usize) -> Result<Self, Error> {
        if max_urls == 0 {
            return Err(Error::MaxUrlsZero);
        }
        Ok(Self {
            items: Vec::new(),
            max_urls,
        })
    }

    /// Number of URLs currently stored.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the sitemap contains no URLs.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The configured URL limit.
    pub fn max_urls(&self) -> usize {
        self.max_urls
    }

    /// URLs in insertion order.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Add a URL.
    ///
    /// `priority`, when set, must be a finite number from 0.0 through 1.0.
    /// `loc` must be an absolute `http` or `https` URL. Relative URLs are rejected.
    ///
    /// # Examples
    ///
    /// ```
    /// use rumenx_sitemap::{ChangeFreq, Sitemap};
    ///
    /// let mut sitemap = Sitemap::new();
    /// sitemap
    ///     .add(
    ///         "https://example.com/",
    ///         None,
    ///         Some(0.5),
    ///         Some(ChangeFreq::Weekly),
    ///     )
    ///     .unwrap();
    /// assert!(sitemap.to_xml().contains("<priority>0.5</priority>"));
    /// ```
    pub fn add(
        &mut self,
        loc: impl Into<String>,
        lastmod: Option<DateTime<Utc>>,
        priority: Option<f64>,
        changefreq: Option<ChangeFreq>,
    ) -> Result<&mut Self, Error> {
        let mut item = Item::new(loc);
        item.lastmod = lastmod;
        item.priority = priority;
        item.changefreq = changefreq;
        self.add_item(item)
    }

    /// Add a fully populated item.
    pub fn add_item(&mut self, item: Item) -> Result<&mut Self, Error> {
        if self.items.len() >= self.max_urls {
            return Err(Error::TooManyUrls(self.max_urls));
        }
        validate_item(&item)?;
        self.items.push(item);
        Ok(self)
    }
}

pub(crate) fn validate_absolute_url(value: &str, context: &'static str) -> Result<(), Error> {
    let url = Url::parse(value).map_err(|_| Error::InvalidUrl {
        context,
        value: value.to_owned(),
    })?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(Error::InvalidUrl {
            context,
            value: value.to_owned(),
        });
    }
    Ok(())
}

fn require_text(value: &str, context: &'static str) -> Result<(), Error> {
    if value.trim().is_empty() {
        Err(Error::Required(context))
    } else {
        Ok(())
    }
}

fn validate_priority(priority: f64) -> Result<(), Error> {
    if !priority.is_finite() || !(0.0..=1.0).contains(&priority) {
        return Err(Error::PriorityOutOfRange);
    }
    Ok(())
}

fn validate_item(item: &Item) -> Result<(), Error> {
    validate_absolute_url(&item.loc, "loc")?;
    if let Some(priority) = item.priority {
        validate_priority(priority)?;
    }
    for image in &item.images {
        validate_absolute_url(&image.url, "image URL")?;
    }
    for video in &item.videos {
        validate_absolute_url(&video.thumbnail_url, "video thumbnail URL")?;
        require_text(&video.title, "video title")?;
        require_text(&video.description, "video description")?;
        if let Some(url) = &video.content_url {
            validate_absolute_url(url, "video content URL")?;
        }
        if let Some(url) = &video.player_url {
            validate_absolute_url(url, "video player URL")?;
        }
    }
    for translation in &item.translations {
        require_text(&translation.language, "translation language")?;
        validate_absolute_url(&translation.url, "translation URL")?;
    }
    for alternate in &item.alternates {
        validate_absolute_url(&alternate.url, "alternate URL")?;
    }
    if let Some(news) = &item.news {
        require_text(&news.site_name, "news site name")?;
        require_text(&news.language, "news language")?;
        require_text(&news.title, "news title")?;
    }
    Ok(())
}
