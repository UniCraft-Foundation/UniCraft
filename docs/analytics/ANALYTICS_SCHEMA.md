# UniCraft Database Schema & Security Policy

## Schema: `telemetry`

All tables reside in the isolated PostgreSQL schema `telemetry`.

### Tables Overview

1. `telemetry.installations`: Tracks anonymous installation devices, country code, OS, locale, consent status.
2. `telemetry.sessions`: Tracks session start, end, duration, and active workspace module.
3. `telemetry.events`: Sanitized product usage events with strict JSON metadata whitelist.
4. `telemetry.daily_usage`: Pre-aggregated daily metrics by date, country, OS, module, application version.
5. `telemetry.country_statistics`: Aggregated adoption and growth metrics per ISO country code.
6. `telemetry.performance_metrics`: Coarse latency and performance percentiles (startup, FPS buckets).
7. `telemetry.crash_reports`: Sanitized crash category and stack hash reports.
8. `telemetry.telemetry_consent`: Auditable log of consent status changes.

## Row Level Security (RLS)

- **Public / Anonymous Access**: Direct SELECT, INSERT, UPDATE, and DELETE operations are **DENIED** on all 8 tables.
- **Service Role Access**: Supabase Edge Functions interact with tables using `service_role` or RPC security definer helpers.
- **Retention**: Raw events and sessions older than 90 days are automatically purged by `telemetry.cleanup_old_telemetry()`.
