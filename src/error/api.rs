//! HTTP-level API errors returned by Lichess.

use std::fmt;

use reqwest::StatusCode;

/// An error response returned by the Lichess HTTP API.
///
/// Carries the raw [`StatusCode`], a [`kind`](ApiErrorKind) derived from it so
/// callers can match without comparing magic numbers, and the optional
/// human-readable `message` parsed from the `{ "error": ... }` body (or, for
/// a `text/plain` error response, the body text itself).
#[derive(Debug, Clone)]
pub struct ApiError {
    /// The HTTP status code of the response.
    pub status: StatusCode,
    /// A matchable classification of the failure.
    pub kind: ApiErrorKind,
    /// The message extracted from the response body, when present.
    pub message: Option<String>,
}

impl ApiError {
    /// Builds an [`ApiError`] from a status code, optional body message, and an
    /// optional `Retry-After` value (seconds) read from the response headers.
    pub(crate) fn new(
        status: StatusCode,
        message: Option<String>,
        retry_after_secs: Option<u64>,
    ) -> Self {
        Self {
            kind: ApiErrorKind::from_status(status, retry_after_secs),
            status,
            message,
        }
    }

    /// Returns the error reclassified to `kind`, preserving the status and
    /// message. Used by endpoints that give an HTTP status a more specific
    /// meaning than the status alone conveys.
    pub(crate) fn with_kind(mut self, kind: ApiErrorKind) -> Self {
        self.kind = kind;
        self
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Lichess API error {}: {}",
            self.status.as_u16(),
            self.kind
        )?;
        if let Some(message) = &self.message {
            write!(formatter, " - {message}")?;
        }
        Ok(())
    }
}

impl std::error::Error for ApiError {}

/// A classification of an [`ApiError`], derived from the HTTP status code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApiErrorKind {
    /// `400` — the request was malformed or rejected.
    BadRequest,
    /// `401` — authentication is missing or invalid.
    Unauthorized,
    /// `403` — the token lacks the required scope/permission.
    Forbidden,
    /// `404` — the resource does not exist.
    NotFound,
    /// `409` — the request conflicts with the current state.
    Conflict,
    /// `413` — the request payload is too large.
    PayloadTooLarge,
    /// `429` — too many requests; back off before retrying.
    RateLimited {
        /// Seconds to wait before retrying, from the `Retry-After` header.
        retry_after_secs: Option<u64>,
    },
    /// `500`–`599` — a server-side error.
    Server,
    /// `401` on a Swiss tournament edit/schedule request — the authenticated
    /// user is not permitted to edit this Swiss (Lichess `SwissUnauthorisedEdit`),
    /// as opposed to a missing or invalid token ([`Unauthorized`](Self::Unauthorized)).
    SwissUnauthorizedEdit,
    /// `503` from the player opening explorer (`GET /player`) — its indexing
    /// queue is full; retry later. Distinct from a generic
    /// [`Server`](Self::Server) failure.
    ExplorerIndexingQueueFull,
    /// Any other status code not otherwise classified.
    Unexpected(u16),
}

impl ApiErrorKind {
    /// Maps an HTTP status code to a kind. Pure; unit-tested.
    fn from_status(status: StatusCode, retry_after_secs: Option<u64>) -> Self {
        match status.as_u16() {
            400 => Self::BadRequest,
            401 => Self::Unauthorized,
            403 => Self::Forbidden,
            404 => Self::NotFound,
            409 => Self::Conflict,
            413 => Self::PayloadTooLarge,
            429 => Self::RateLimited { retry_after_secs },
            500..=599 => Self::Server,
            other => Self::Unexpected(other),
        }
    }

    /// The fixed phrase a kind displays as, before the detail some kinds
    /// carry (see [`Display`](fmt::Display)). One line per variant, so a new
    /// kind grows this table rather than the formatting logic.
    fn label(self) -> &'static str {
        match self {
            Self::BadRequest => "bad request",
            Self::Unauthorized => "unauthorized",
            Self::Forbidden => "forbidden",
            Self::NotFound => "not found",
            Self::Conflict => "conflict",
            Self::PayloadTooLarge => "payload too large",
            Self::RateLimited { .. } => "rate limited",
            Self::Server => "server error",
            Self::SwissUnauthorizedEdit => "not allowed to edit this swiss",
            Self::ExplorerIndexingQueueFull => "explorer indexing queue is full",
            Self::Unexpected(_) => "unexpected status",
        }
    }
}

impl fmt::Display for ApiErrorKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())?;
        match self {
            Self::RateLimited {
                retry_after_secs: Some(seconds),
            } => write!(formatter, " (retry after {seconds}s)"),
            Self::Unexpected(code) => write!(formatter, " {code}"),
            // A new kind that carries data needs its own arm above, or it
            // displays its label alone.
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(code: u16) -> ApiErrorKind {
        ApiErrorKind::from_status(StatusCode::from_u16(code).unwrap(), None)
    }

    #[test]
    fn maps_documented_status_codes() {
        assert_eq!(kind(400), ApiErrorKind::BadRequest);
        assert_eq!(kind(401), ApiErrorKind::Unauthorized);
        assert_eq!(kind(403), ApiErrorKind::Forbidden);
        assert_eq!(kind(404), ApiErrorKind::NotFound);
        assert_eq!(kind(409), ApiErrorKind::Conflict);
        assert_eq!(kind(413), ApiErrorKind::PayloadTooLarge);
    }

    #[test]
    fn maps_server_and_unexpected_ranges() {
        assert_eq!(kind(500), ApiErrorKind::Server);
        assert_eq!(kind(503), ApiErrorKind::Server);
        assert_eq!(kind(418), ApiErrorKind::Unexpected(418));
    }

    #[test]
    fn rate_limit_preserves_retry_after() {
        let limited = ApiErrorKind::from_status(StatusCode::TOO_MANY_REQUESTS, Some(42));
        assert_eq!(
            limited,
            ApiErrorKind::RateLimited {
                retry_after_secs: Some(42)
            }
        );
    }

    #[test]
    fn with_kind_reclassifies_but_keeps_status_and_message() {
        let reclassified = ApiError::new(StatusCode::UNAUTHORIZED, Some("nope".into()), None)
            .with_kind(ApiErrorKind::SwissUnauthorizedEdit);
        assert_eq!(reclassified.kind, ApiErrorKind::SwissUnauthorizedEdit);
        assert_eq!(reclassified.status, StatusCode::UNAUTHORIZED);
        assert_eq!(reclassified.message.as_deref(), Some("nope"));
    }

    #[test]
    fn every_kind_displays_its_phrase() {
        let expected = [
            (ApiErrorKind::BadRequest, "bad request"),
            (ApiErrorKind::Unauthorized, "unauthorized"),
            (ApiErrorKind::Forbidden, "forbidden"),
            (ApiErrorKind::NotFound, "not found"),
            (ApiErrorKind::Conflict, "conflict"),
            (ApiErrorKind::PayloadTooLarge, "payload too large"),
            (ApiErrorKind::Server, "server error"),
            (
                ApiErrorKind::SwissUnauthorizedEdit,
                "not allowed to edit this swiss",
            ),
            (
                ApiErrorKind::ExplorerIndexingQueueFull,
                "explorer indexing queue is full",
            ),
        ];
        for (kind, phrase) in expected {
            assert_eq!(kind.to_string(), phrase);
        }
    }

    #[test]
    fn kinds_with_detail_display_it_after_their_phrase() {
        let limited = |seconds| ApiErrorKind::RateLimited {
            retry_after_secs: seconds,
        };
        assert_eq!(
            limited(Some(42)).to_string(),
            "rate limited (retry after 42s)"
        );
        assert_eq!(limited(None).to_string(), "rate limited");
        assert_eq!(
            ApiErrorKind::Unexpected(418).to_string(),
            "unexpected status 418"
        );
    }

    #[test]
    fn display_includes_status_and_message() {
        let error = ApiError::new(StatusCode::NOT_FOUND, Some("Not found.".into()), None);
        assert_eq!(
            error.to_string(),
            "Lichess API error 404: not found - Not found."
        );
    }
}
