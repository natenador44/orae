use axum::{extract::FromRequestParts, http::StatusCode};
use jiff::tz::TimeZone;

/// Extract the Timezone header from the request, and treat it as non-optional
pub struct TimezoneHeader(pub TimeZone);

impl<S> FromRequestParts<S> for TimezoneHeader
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let Some(header_val) = parts.headers.get("X-Timezone") else {
            return Err((StatusCode::BAD_REQUEST, "Missing X-Timezone header"));
        };

        let tz_str = header_val.to_str().map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                "Invalid X-Timezone header encoding",
            )
        })?;

        TimeZone::get(tz_str)
            .map(TimezoneHeader)
            .map_err(|_| (StatusCode::BAD_REQUEST, "Unknown IANA timezone"))
    }
}

/// Extract the Timezone header from the request, and treat it as non-optional
pub struct OptTimezoneHeader(pub Option<TimeZone>);

impl<S> FromRequestParts<S> for OptTimezoneHeader
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let Some(header_val) = parts.headers.get("X-Timezone") else {
            return Ok(OptTimezoneHeader(None));
        };

        let tz_str = header_val.to_str().map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                "Invalid X-Timezone header encoding",
            )
        })?;

        TimeZone::get(tz_str)
            .map(|tz| OptTimezoneHeader(Some(tz)))
            .map_err(|_| (StatusCode::BAD_REQUEST, "Unknown IANA timezone"))
    }
}
