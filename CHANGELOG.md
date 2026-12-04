# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- A Moonsighting calculation preset, exposed through `/api/v1/methods`.
- A `school` query parameter for Shafi and Hanafi Asr calculations on both the
  single-date and range endpoints.
- Serving of a built web UI through `STATIC_DIR`, with the API as the SPA
  fallback.
- Container build files (`Dockerfile`, `Cargo.lock`).
- Range endpoint tests and a CI formatting/test workflow.

### Changed

- All API routes now live under `/api/v1`; the previous unversioned `/api/*`
  paths return a JSON 404. `/health` stays unversioned for probes.
- Unknown calculation methods return 400 instead of silently falling back to
  MWL.
- The service binds to `0.0.0.0` so it is reachable from other containers.
- Range calculations run on the blocking pool and are capped at 366 days.
- Imsak is derived from `Settings::imsak` (default: fajr minus 10 minutes).
- Unknown `/api/*` paths return a JSON 404.

### Fixed

- `tehran` uses the Jafari preset instead of silently using the wrong method.
- Reject NaN coordinates and out-of-range timezone offsets.
- Correct the version and range endpoint documentation.
- Install `wget` in the runtime image so container health checks work.
