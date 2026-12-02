/// Errors returned while building or rendering a sitemap.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// The value is not an absolute `http` or `https` URL.
    #[error("{context} is not an absolute http(s) URL: {value}")]
    InvalidUrl {
        /// Which field failed.
        context: &'static str,
        /// The rejected value.
        value: String,
    },

    /// A priority was outside `0.0..=1.0` or was not a finite number.
    #[error("priority must be between 0.0 and 1.0")]
    PriorityOutOfRange,

    /// The sitemap already holds the configured maximum number of URLs.
    #[error("sitemap has reached the maximum of {0} URLs")]
    TooManyUrls(usize),

    /// `Sitemap::try_with_max_urls(0)` was called.
    #[error("the maximum number of URLs must be at least 1")]
    MaxUrlsZero,

    /// A required text field was empty.
    #[error("{0} is required")]
    Required(&'static str),
}
