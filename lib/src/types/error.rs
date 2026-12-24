use std::fmt::Display;

use reqwest::StatusCode;
use scraper::error::SelectorErrorKind;

#[cfg(feature = "svg")]
use crate::svg::svg_renderer::BuilderError;

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::CssSelectorError(e) => write!(f, "Unable to parse CSS selector: {e}"),
            Error::HtmlAttributeMissing(e) => write!(f, "HTML attribute not found: {e}"),
            Error::GithubTooltipMissing => write!(f, "GitHub tooltip not found"),
            Error::GithubUnexpectedTooltipMessage(content) => write!(
                f,
                "Unable to parse GitHub's tooltip content as it's format is unexpected: {content}",
            ),
            Error::UnableToParseDate(e) => write!(f, "Unable to parse date: {e}"),
            Error::UnableToParseJson(e) => write!(f, "Unable to parse JSON: {e}"),
            Error::ReqwestError {
                message,
                debug_message: _,
            } => write!(f, "Request failed: {message}"),
            Error::GitError(e) => write!(f, "Git error: {e}"),
            Error::UserNotFound => write!(f, "The specified user was not found"),
            Error::RepositoryCloningTimedOut => write!(f, "Repository cloning timed out"),

            #[cfg(feature = "svg")]
            Error::SvgBuilderError(e) => write!(f, "SVG builder error: {e}"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    CssSelectorError(String),
    HtmlAttributeMissing(&'static str),
    GithubTooltipMissing,
    GithubUnexpectedTooltipMessage(String),
    UnableToParseDate(String),
    UnableToParseJson(String),
    ReqwestError {
        message: String,
        debug_message: String,
    },
    GitError(String),
    UserNotFound,
    RepositoryCloningTimedOut,

    #[cfg(feature = "svg")]
    SvgBuilderError(BuilderError),
}

#[cfg(feature = "svg")]
impl From<BuilderError> for Error {
    fn from(error: BuilderError) -> Self {
        Self::SvgBuilderError(error)
    }
}

impl From<Error> for (StatusCode, String) {
    fn from(error: Error) -> Self {
        (StatusCode::INTERNAL_SERVER_ERROR, format!("{error}"))
    }
}

impl From<SelectorErrorKind<'_>> for Error {
    fn from(value: SelectorErrorKind<'_>) -> Self {
        Self::CssSelectorError(value.to_string())
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::ReqwestError {
            message: error.to_string(),
            debug_message: format!("{error:?}"),
        }
    }
}

impl From<serde_json::Error> for Error {
    fn from(value: serde_json::Error) -> Self {
        Self::UnableToParseJson(value.to_string())
    }
}

#[cfg(feature = "git")]
impl From<git2::Error> for Error {
    fn from(value: git2::Error) -> Self {
        Self::GitError(value.to_string())
    }
}

#[cfg(feature = "git")]
impl From<&git2::Error> for Error {
    fn from(value: &git2::Error) -> Self {
        Self::GitError(value.to_string())
    }
}
