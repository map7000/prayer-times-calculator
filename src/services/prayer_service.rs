use chrono::{Datelike, NaiveDate};
use prayer_times_calculator::{
    calculator::PrayerCalculator,
    methods,
    models::{AsrJuristic, CalculationRequest, Settings, TimeOffsets},
};

use crate::api::error::AppError;
use crate::api::models::request::PrayerQueryParams;

pub fn calculate_from_query(
    params: PrayerQueryParams,
    requested_date: NaiveDate,
) -> Result<(prayer_times_calculator::Times, String, (f64, f64), f64), AppError> {
    // `contains` (unlike `<`/`>`) rejects NaN as well as out-of-range values.
    if !(-90.0..=90.0).contains(&params.lat) {
        return Err(AppError::BadRequest(
            "Latitude must be between -90 and 90".into(),
        ));
    }
    if !(-180.0..=180.0).contains(&params.lng) {
        return Err(AppError::BadRequest(
            "Longitude must be between -180 and 180".into(),
        ));
    }
    if let Some(timezone) = params.timezone {
        if !timezone.is_finite() || !(-12.0..=14.0).contains(&timezone) {
            return Err(AppError::BadRequest(
                "Timezone offset must be between -12 and 14 hours".into(),
            ));
        }
    }

    // Normalize method name and map it to the correct Params preset
    let method_name = params
        .method
        .unwrap_or_else(|| "MWL".to_string())
        .to_lowercase();

    let method_params = match method_name.as_str() {
        "mwl" => methods::mwl(),
        "isna" => methods::isna(),
        "egypt" => methods::egypt(),
        "makkah" => methods::makkah(),
        "karachi" => methods::karachi(),
        "tehran" => methods::tehran(),
        "jafari" => methods::jafari(),
        "gulf" => methods::gulf(),
        "kuwait" => methods::kuwait(),
        "qatar" => methods::qatar(),
        "singapore" => methods::singapore(),
        "france" => methods::france(),
        "turkey" => methods::turkey(),
        "russia" => methods::russia(),
        "dubai" => methods::dubai(),
        "jakim" => methods::jakim(),
        "tunisia" => methods::tunisia(),
        "algeria" => methods::algeria(),
        "kemenag" => methods::kemenag(),
        "morocco" => methods::morocco(),
        "portugal" => methods::portugal(),
        "jordan" => methods::jordan(),
        "moonsighting" => methods::moonsighting(),
        _ => {
            return Err(AppError::BadRequest(format!(
                "Unknown calculation method: '{method_name}'. See /api/v1/methods for the supported methods."
            )))
        }
    };

    // 0 = Shafi (standard), 1 = Hanafi. Matches the AlAdhan `school` parameter
    // so existing clients can keep their preferred Asr calculation.
    let school = params.school.unwrap_or(0);
    let asr = match school {
        0 => AsrJuristic::Standard,
        1 => AsrJuristic::Hanafi,
        _ => {
            return Err(AppError::BadRequest(format!(
                "Unsupported school: {school}; use 0 (Shafi) or 1 (Hanafi)"
            )))
        }
    };

    // Build the request object expected by PrayerCalculator
    let req = CalculationRequest {
        year: requested_date.year(),
        month: requested_date.month(),
        day: requested_date.day(),
        lat: params.lat,
        lng: params.lng,
        elv: 0.0, // Default elevation
        timezone: params.timezone.unwrap_or(0.0),
        params: method_params,
        settings: Settings {
            asr,
            ..Settings::default()
        },
        offsets: TimeOffsets::default(),
    };

    // Execute calculation
    let times =
        PrayerCalculator::calculate(&req).map_err(|e| AppError::Calculation(e.to_string()))?;

    Ok((times, method_name, (params.lat, params.lng), req.timezone))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(method: &str, school: Option<u8>) -> PrayerQueryParams {
        PrayerQueryParams {
            lat: 21.4225,
            lng: 39.8262,
            date: None,
            method: Some(method.to_string()),
            timezone: Some(3.0),
            school,
        }
    }

    fn date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 4, 15).unwrap()
    }

    #[test]
    fn unknown_method_is_rejected_instead_of_silently_falling_back() {
        let result = calculate_from_query(params("umm_al_qura", None), date());
        assert!(matches!(result, Err(AppError::BadRequest(_))));
    }

    #[test]
    fn method_names_are_case_insensitive() {
        let lower = calculate_from_query(params("makkah", None), date()).unwrap();
        let upper = calculate_from_query(params("MAKKAH", None), date()).unwrap();
        assert_eq!(lower.0.fajr, upper.0.fajr);
        assert_eq!(upper.1, "makkah");
    }

    #[test]
    fn tehran_uses_the_tehran_preset_not_jafari() {
        let (tehran, _, _, _) = calculate_from_query(params("tehran", None), date()).unwrap();
        let (jafari, _, _, _) = calculate_from_query(params("jafari", None), date()).unwrap();
        assert_ne!(tehran.fajr, jafari.fajr);
        assert_ne!(tehran.maghrib, jafari.maghrib);
    }

    #[test]
    fn hanafi_school_produces_a_later_asr() {
        let (shafi, _, _, _) = calculate_from_query(params("mwl", Some(0)), date()).unwrap();
        let (hanafi, _, _, _) = calculate_from_query(params("mwl", Some(1)), date()).unwrap();
        assert!(hanafi.asr > shafi.asr);
    }

    #[test]
    fn out_of_range_school_is_rejected() {
        let result = calculate_from_query(params("mwl", Some(2)), date());
        assert!(matches!(result, Err(AppError::BadRequest(_))));
    }

    #[test]
    fn nan_coordinates_are_rejected() {
        let mut nan_lat = params("mwl", None);
        nan_lat.lat = f64::NAN;
        assert!(matches!(
            calculate_from_query(nan_lat, date()),
            Err(AppError::BadRequest(_))
        ));

        let mut nan_lng = params("mwl", None);
        nan_lng.lng = f64::NAN;
        assert!(matches!(
            calculate_from_query(nan_lng, date()),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn out_of_range_timezone_is_rejected() {
        let mut request = params("mwl", None);
        request.timezone = Some(15.0);
        assert!(matches!(
            calculate_from_query(request, date()),
            Err(AppError::BadRequest(_))
        ));

        let mut request = params("mwl", None);
        request.timezone = Some(f64::NAN);
        assert!(matches!(
            calculate_from_query(request, date()),
            Err(AppError::BadRequest(_))
        ));
    }
}
