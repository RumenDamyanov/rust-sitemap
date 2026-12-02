use chrono::{TimeZone, Utc};

use crate::{
    Alternate, ChangeFreq, Error, GoogleNews, Image, Item, MAX_URLS, Sitemap, SitemapIndex,
    Translation, Video,
};

fn time() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, 1, 15, 4, 5).unwrap()
}

fn sample() -> Item {
    let mut item = Item::new("https://example.com/products");
    item.lastmod = Some(time());
    item.changefreq = Some(ChangeFreq::Weekly);
    item.priority = Some(0.8);
    item.title = Some("Products & more".to_owned());
    item.images.push(Image {
        url: "https://example.com/img/a.jpg".to_owned(),
        title: Some("Hero <1> & co".to_owned()),
        caption: Some("A \"caption's\"".to_owned()),
    });
    item.images.push(Image {
        url: "https://example.com/img/b.jpg".to_owned(),
        title: None,
        caption: None,
    });
    item.videos.push(Video {
        thumbnail_url: "https://example.com/thumb.jpg".to_owned(),
        title: "Clip".to_owned(),
        description: "A clip".to_owned(),
        content_url: Some("https://example.com/clip.mp4".to_owned()),
        player_url: Some("https://example.com/player".to_owned()),
        duration: Some(90),
    });
    item.videos.push(Video {
        thumbnail_url: "https://example.com/thumb2.jpg".to_owned(),
        title: "Still".to_owned(),
        description: "No media".to_owned(),
        content_url: None,
        player_url: None,
        duration: Some(0),
    });
    item.videos.push(Video {
        thumbnail_url: "https://example.com/thumb3.jpg".to_owned(),
        title: "Open".to_owned(),
        description: "No duration".to_owned(),
        content_url: None,
        player_url: None,
        duration: None,
    });
    item.translations.push(Translation {
        language: "fr".to_owned(),
        url: "https://example.com/fr/products".to_owned(),
    });
    item.alternates.push(Alternate {
        url: "https://m.example.com/products".to_owned(),
        media: Some("only screen and (max-width: 640px)".to_owned()),
    });
    item.alternates.push(Alternate {
        url: "https://example.com/products/print".to_owned(),
        media: None,
    });
    item.news = Some(GoogleNews {
        site_name: "Example News".to_owned(),
        language: "en".to_owned(),
        publication_date: time(),
        title: "Launch".to_owned(),
        keywords: Some("launch,shop".to_owned()),
    });
    item
}

#[test]
fn add_and_render_rich_sitemap() {
    let mut sitemap = Sitemap::new();
    sitemap
        .add(
            "https://example.com/",
            None,
            Some(1.0),
            Some(ChangeFreq::Daily),
        )
        .unwrap();
    sitemap
        .add("https://example.com/about", Some(time()), Some(0.0), None)
        .unwrap();
    sitemap.add_item(sample()).unwrap();

    assert_eq!(sitemap.len(), 3);
    assert!(!sitemap.is_empty());
    assert_eq!(sitemap.max_urls(), MAX_URLS);
    assert_eq!(sitemap.items()[0].loc, "https://example.com/");

    let xml = sitemap.to_xml();
    assert!(xml.contains("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(xml.contains("xmlns:image="));
    assert!(xml.contains("xmlns:video="));
    assert!(xml.contains("xmlns:news="));
    assert!(xml.contains("xmlns:xhtml="));
    assert!(xml.contains("<priority>1.0</priority>"));
    assert!(xml.contains("<priority>0.0</priority>"));
    assert!(xml.contains("<priority>0.8</priority>"));
    assert!(xml.contains("<changefreq>daily</changefreq>"));
    assert!(xml.contains("<changefreq>weekly</changefreq>"));
    assert!(xml.contains("2026-03-01T15:04:05Z"));
    assert!(xml.contains("&amp;"));
    assert!(xml.contains("Hero &lt;1&gt; &amp; co"));
    assert!(xml.contains("A &quot;caption&apos;s&quot;"));
    assert!(xml.contains("<video:duration>90</video:duration>"));
    assert!(!xml.contains("<video:duration>0</video:duration>"));
    assert!(xml.contains("hreflang=\"fr\""));
    assert!(xml.contains("media=\"only screen and (max-width: 640px)\""));
    assert!(xml.contains("<news:keywords>launch,shop</news:keywords>"));

    let txt = sitemap.to_txt();
    assert_eq!(
        txt,
        "https://example.com/\nhttps://example.com/about\nhttps://example.com/products\n"
    );

    let html = sitemap.to_html();
    assert!(html.contains("3 URLs"));
    assert!(html.contains("Products &amp; more"));
    assert!(html.contains("Last modified"));
    assert!(html.contains("Change frequency weekly"));
    assert!(html.contains("Priority 0.8"));
    assert!(html.contains(">https://example.com/</a><p>"));

    let news = sitemap.to_google_news();
    assert!(news.contains("xmlns:news="));
    assert_eq!(news.matches("<loc>").count(), 1);
    assert!(news.contains("<news:name>Example News</news:name>"));
}

#[test]
fn plain_url_renders_without_optional_fields() {
    let mut sitemap = Sitemap::default();
    sitemap
        .add("http://example.com/plain", None, None, None)
        .unwrap();
    let xml = sitemap.to_xml();
    assert!(!xml.contains("xmlns:image"));
    assert!(!xml.contains("<lastmod>"));
    assert!(!xml.contains("<priority>"));
    let html = sitemap.to_html();
    assert!(html.contains(">http://example.com/plain</a></li>"));
    assert!(!html.contains("</a><p>"));
    let news = sitemap.to_google_news();
    assert!(!news.contains("<url>"));
    assert_eq!(sitemap.to_txt(), "http://example.com/plain\n");
}

#[test]
fn news_without_keywords_and_html_priority_only() {
    let mut item = Item::new("https://example.com/news");
    item.priority = Some(0.5);
    item.news = Some(GoogleNews {
        site_name: "Daily".to_owned(),
        language: "en".to_owned(),
        publication_date: time(),
        title: "Story".to_owned(),
        keywords: None,
    });
    let mut sitemap = Sitemap::new();
    sitemap.add_item(item).unwrap();
    let xml = sitemap.to_xml();
    assert!(xml.contains("xmlns:news="));
    assert!(!xml.contains("<news:keywords>"));
    let html = sitemap.to_html();
    assert!(html.contains("<p>Priority 0.5</p>"));
}

#[test]
fn html_shows_only_lastmod_or_only_frequency() {
    let mut sitemap = Sitemap::new();
    sitemap
        .add("https://example.com/a", Some(time()), None, None)
        .unwrap();
    sitemap
        .add(
            "https://example.com/b",
            None,
            None,
            Some(ChangeFreq::Monthly),
        )
        .unwrap();
    let html = sitemap.to_html();
    assert!(html.contains("<p>Last modified 2026-03-01T15:04:05Z</p>"));
    assert!(html.contains("<p>Change frequency monthly</p>"));
}

#[test]
fn every_change_frequency_renders() {
    let freqs = [
        ChangeFreq::Always,
        ChangeFreq::Hourly,
        ChangeFreq::Daily,
        ChangeFreq::Weekly,
        ChangeFreq::Monthly,
        ChangeFreq::Yearly,
        ChangeFreq::Never,
    ];
    let mut sitemap = Sitemap::new();
    for (index, freq) in freqs.iter().enumerate() {
        sitemap
            .add(
                format!("https://example.com/{index}"),
                None,
                None,
                Some(*freq),
            )
            .unwrap();
    }
    let xml = sitemap.to_xml();
    for freq in freqs {
        assert!(xml.contains(freq.as_str()));
    }
}

#[test]
fn rejects_bad_urls_and_priorities() {
    let mut sitemap = Sitemap::new();
    assert!(matches!(
        sitemap.add("not a url", None, None, None),
        Err(Error::InvalidUrl { context: "loc", .. })
    ));
    assert!(matches!(
        sitemap.add("ftp://example.com/a", None, None, None),
        Err(Error::InvalidUrl { .. })
    ));
    assert!(matches!(
        sitemap.add("https://", None, None, None),
        Err(Error::InvalidUrl { .. })
    ));
    assert!(matches!(
        sitemap.add("https://example.com/a", None, Some(f64::NAN), None),
        Err(Error::PriorityOutOfRange)
    ));
    assert!(matches!(
        sitemap.add("https://example.com/a", None, Some(1.1), None),
        Err(Error::PriorityOutOfRange)
    ));
    assert!(matches!(
        sitemap.add("https://example.com/a", None, Some(-0.1), None),
        Err(Error::PriorityOutOfRange)
    ));
}

#[test]
fn rejects_incomplete_rich_fields() {
    let mut sitemap = Sitemap::new();
    let mut image = Item::new("https://example.com/a");
    image.images.push(Image {
        url: "notaurl".to_owned(),
        title: None,
        caption: None,
    });
    assert!(matches!(
        sitemap.add_item(image),
        Err(Error::InvalidUrl {
            context: "image URL",
            ..
        })
    ));

    let mut video = Item::new("https://example.com/a");
    video.videos.push(Video {
        thumbnail_url: "https://example.com/t.jpg".to_owned(),
        title: "  ".to_owned(),
        description: "ok".to_owned(),
        content_url: None,
        player_url: None,
        duration: None,
    });
    assert!(matches!(
        sitemap.add_item(video),
        Err(Error::Required("video title"))
    ));

    let mut described = Item::new("https://example.com/a");
    described.videos.push(Video {
        thumbnail_url: "https://example.com/t.jpg".to_owned(),
        title: "Title".to_owned(),
        description: "".to_owned(),
        content_url: Some("ftp://example.com/v.mp4".to_owned()),
        player_url: None,
        duration: None,
    });
    assert!(matches!(
        sitemap.add_item(described),
        Err(Error::Required("video description"))
    ));

    let mut content = Item::new("https://example.com/a");
    content.videos.push(Video {
        thumbnail_url: "https://example.com/t.jpg".to_owned(),
        title: "Title".to_owned(),
        description: "Desc".to_owned(),
        content_url: Some("relative".to_owned()),
        player_url: Some("https://example.com/play".to_owned()),
        duration: None,
    });
    assert!(matches!(
        sitemap.add_item(content),
        Err(Error::InvalidUrl {
            context: "video content URL",
            ..
        })
    ));

    let mut player = Item::new("https://example.com/a");
    player.videos.push(Video {
        thumbnail_url: "javascript:alert(1)".to_owned(),
        title: "Title".to_owned(),
        description: "Desc".to_owned(),
        content_url: None,
        player_url: Some("https://example.com/play".to_owned()),
        duration: None,
    });
    assert!(matches!(
        sitemap.add_item(player),
        Err(Error::InvalidUrl {
            context: "video thumbnail URL",
            ..
        })
    ));

    let mut bad_player = Item::new("https://example.com/a");
    bad_player.videos.push(Video {
        thumbnail_url: "https://example.com/t.jpg".to_owned(),
        title: "Title".to_owned(),
        description: "Desc".to_owned(),
        content_url: None,
        player_url: Some("not-a-url".to_owned()),
        duration: None,
    });
    assert!(matches!(
        sitemap.add_item(bad_player),
        Err(Error::InvalidUrl {
            context: "video player URL",
            ..
        })
    ));

    let mut translation = Item::new("https://example.com/a");
    translation.translations.push(Translation {
        language: "".to_owned(),
        url: "https://example.com/fr".to_owned(),
    });
    assert!(matches!(
        sitemap.add_item(translation),
        Err(Error::Required("translation language"))
    ));

    let mut bad_translation = Item::new("https://example.com/a");
    bad_translation.translations.push(Translation {
        language: "fr".to_owned(),
        url: "http://".to_owned(),
    });
    assert!(matches!(
        sitemap.add_item(bad_translation),
        Err(Error::InvalidUrl {
            context: "translation URL",
            ..
        })
    ));

    let mut alternate = Item::new("https://example.com/a");
    alternate.alternates.push(Alternate {
        url: "/mobile".to_owned(),
        media: None,
    });
    assert!(matches!(
        sitemap.add_item(alternate),
        Err(Error::InvalidUrl {
            context: "alternate URL",
            ..
        })
    ));

    let mut news = Item::new("https://example.com/a");
    news.news = Some(GoogleNews {
        site_name: "".to_owned(),
        language: "en".to_owned(),
        publication_date: time(),
        title: "T".to_owned(),
        keywords: None,
    });
    assert!(matches!(
        sitemap.add_item(news),
        Err(Error::Required("news site name"))
    ));

    let mut language = Item::new("https://example.com/a");
    language.news = Some(GoogleNews {
        site_name: "Daily".to_owned(),
        language: " ".to_owned(),
        publication_date: time(),
        title: "T".to_owned(),
        keywords: None,
    });
    assert!(matches!(
        sitemap.add_item(language),
        Err(Error::Required("news language"))
    ));

    let mut title = Item::new("https://example.com/a");
    title.news = Some(GoogleNews {
        site_name: "Daily".to_owned(),
        language: "en".to_owned(),
        publication_date: time(),
        title: "".to_owned(),
        keywords: None,
    });
    assert!(matches!(
        sitemap.add_item(title),
        Err(Error::Required("news title"))
    ));
}

#[test]
fn enforces_the_url_limit() {
    assert!(matches!(
        Sitemap::try_with_max_urls(0),
        Err(Error::MaxUrlsZero)
    ));
    let mut sitemap = Sitemap::try_with_max_urls(1).unwrap();
    sitemap
        .add("https://example.com/a", None, None, None)
        .unwrap();
    let error = sitemap
        .add("https://example.com/b", None, None, None)
        .unwrap_err();
    assert_eq!(error, Error::TooManyUrls(1));
    assert!(error.to_string().contains("maximum of 1"));
    assert!(
        Error::PriorityOutOfRange
            .to_string()
            .contains("between 0.0 and 1.0")
    );
    assert!(Error::MaxUrlsZero.to_string().contains("at least 1"));
    let invalid = Error::InvalidUrl {
        context: "loc",
        value: "notaurl".to_owned(),
    };
    assert!(invalid.to_string().contains("loc"));
    assert!(invalid.to_string().contains("notaurl"));
}

#[test]
fn empty_sitemap_renders() {
    let sitemap = Sitemap::new();
    assert!(sitemap.is_empty());
    assert!(sitemap.to_xml().contains("<urlset"));
    assert_eq!(sitemap.to_txt(), "");
    assert!(sitemap.to_html().contains("0 URLs"));
    assert!(sitemap.to_google_news().contains("<urlset"));
}

#[test]
fn index_lists_sitemap_files() {
    let mut index = SitemapIndex::new();
    assert!(index.is_empty());
    index
        .add("https://example.com/sitemap-pages.xml", None)
        .unwrap();
    index
        .add("https://example.com/sitemap-posts.xml", Some(time()))
        .unwrap();
    assert_eq!(index.len(), 2);
    let xml = index.to_xml();
    assert!(xml.contains("<sitemapindex"));
    assert!(xml.contains("<lastmod>2026-03-01T15:04:05Z</lastmod>"));
    assert_eq!(SitemapIndex::default().len(), 0);
    assert!(matches!(
        index.add("ftp://example.com/sitemap.xml", None),
        Err(Error::InvalidUrl {
            context: "sitemap URL",
            ..
        })
    ));
}

#[test]
fn escaped_ampersand_in_a_plain_url() {
    let mut sitemap = Sitemap::new();
    sitemap
        .add("https://example.com/a?x=1&y=2", None, None, None)
        .unwrap();
    assert!(sitemap.to_xml().contains("x=1&amp;y=2"));
    assert!(sitemap.to_html().contains("x=1&amp;y=2"));
}
