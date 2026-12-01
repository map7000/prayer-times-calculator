use axum::{
    extract::{Query, State},
    Json,
};

use crate::api::error::AppError;
use crate::api::models::request::{PrayerQueryParams, RangeRequest};
use crate::api::models::response::{RangeItem, RangeResponse, RequestMeta};
use crate::services::prayer_service;
use crate::AppState;

use prayer_times_calculator::formatter;

pub async fn get_prayer_times_range(
    State(_state): State<AppState>,
    Query(params): Query<RangeRequest>,
) -> Result<Json<RangeResponse>, AppError> {
    if params.end_date < params.start_date {
        return Err(AppError::InvalidDate(
            "Invalid date range".into(),
            "end_date must be after or equal to start_date".into(),
        ));
    }

    let mut data = Vec::new();
    let mut current = params.start_date;

    while current <= params.end_date {
        let day_params = PrayerQueryParams {
            lat: params.lat,
            lng: params.lng,
            date: Some(current),
            method: params.method.clone(),
            timezone: params.timezone,
            school: params.school,
        };

        let (times, _, _, _) = prayer_service::calculate_from_query(day_params, current)?;

        data.push(RangeItem {
            date: current.to_string(),
            // ✅ FIX: Use the imported `formatter` directly
            fajr: formatter::format_time(times.fajr, true),
            sunrise: formatter::format_time(times.sunrise, true),
            dhuhr: formatter::format_time(times.dhuhr, true),
            asr: formatter::format_time(times.asr, true),
            maghrib: formatter::format_time(times.maghrib, true),
            isha: formatter::format_time(times.isha, true),
        });

        // Safely increment the date by 1 day
        current = current.succ_opt().unwrap_or(current);
    }

    Ok(Json(RangeResponse {
        status: "success".into(),
        data,
        request: RequestMeta {
            date: format!("{} to {}", params.start_date, params.end_date),
            coordinates: (params.lat, params.lng),
            method: params.method,
            timezone: params.timezone,
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::{Query, State};
    use chrono::NaiveDate;

    fn request(start: &str, end: &str) -> RangeRequest {
        RangeRequest {
            lat: 55.75,
            lng: 37.62,
            start_date: NaiveDate::parse_from_str(start, "%Y-%m-%d").unwrap(),
            end_date: NaiveDate::parse_from_str(end, "%Y-%m-%d").unwrap(),
            method: Some("mwl".into()),
            timezone: Some(3.0),
            school: None,
        }
    }

    fn is_hh_mm(value: &str) -> bool {
        value.len() == 5
            && value.as_bytes()[2] == b':'
            && value[..2].bytes().all(|b| b.is_ascii_digit())
            && value[3..].bytes().all(|b| b.is_ascii_digit())
    }

    #[tokio::test]
    async fn includes_both_range_endpoints() {
        let response = get_prayer_times_range(
            State(AppState {}),
            Query(request("2026-12-01", "2026-12-03")),
        )
        .await
        .unwrap()
        .0;

        assert_eq!(response.status, "success");
        let dates: Vec<&str> = response
            .data
            .iter()
            .map(|item| item.date.as_str())
            .collect();
        assert_eq!(dates, ["2026-12-01", "2026-12-02", "2026-12-03"]);
        assert_eq!(response.request.date, "2026-12-01 to 2026-12-03");
        assert_eq!(response.request.coordinates, (55.75, 37.62));
        assert_eq!(response.request.method.as_deref(), Some("mwl"));
    }

    #[tokio::test]
    async fn formats_every_prayer_time_as_hh_mm() {
        let response = get_prayer_times_range(
            State(AppState {}),
            Query(request("2026-06-21", "2026-06-21")),
        )
        .await
        .unwrap()
        .0;

        let day = &response.data[0];
        for value in [
            &day.fajr,
            &day.sunrise,
            &day.dhuhr,
            &day.asr,
            &day.maghrib,
            &day.isha,
        ] {
            assert!(is_hh_mm(value), "unexpected time format: {value}");
        }
    }

    #[tokio::test]
    async fn accepts_a_single_day_range() {
        let response = get_prayer_times_range(
            State(AppState {}),
            Query(request("2026-12-01", "2026-12-01")),
        )
        .await
        .unwrap()
        .0;

        assert_eq!(response.data.len(), 1);
        assert_eq!(response.data[0].date, "2026-12-01");
    }

    #[tokio::test]
    async fn rejects_a_reversed_range() {
        let result = get_prayer_times_range(
            State(AppState {}),
            Query(request("2026-12-03", "2026-12-01")),
        )
        .await;

        assert!(matches!(result, Err(AppError::InvalidDate(_, _))));
    }

    #[tokio::test]
    async fn rejects_out_of_range_coordinates() {
        let mut params = request("2026-12-01", "2026-12-01");
        params.lat = 91.0;

        let result = get_prayer_times_range(State(AppState {}), Query(params)).await;

        assert!(matches!(result, Err(AppError::BadRequest(_))));
    }
}
