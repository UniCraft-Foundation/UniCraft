-- UniCraft Unified Anonymous Telemetry, Analytics & Geographic Insights Schema
-- Supabase Migration File

CREATE SCHEMA IF NOT EXISTS telemetry;

-- Grant usage on schema
GRANT USAGE ON SCHEMA telemetry TO service_role;
GRANT USAGE ON SCHEMA telemetry TO postgres, dashboard_user;

-- 1. installations table
CREATE TABLE IF NOT EXISTS telemetry.installations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    installation_id UUID UNIQUE NOT NULL,
    first_seen_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    consent_status TEXT NOT NULL DEFAULT 'enabled' CHECK (consent_status IN ('enabled', 'disabled', 'custom')),
    consent_updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    application_type TEXT NOT NULL CHECK (application_type IN ('Desktop', 'Website', 'Web App')),
    application_version TEXT NOT NULL,
    build_channel TEXT NOT NULL DEFAULT 'stable',
    operating_system TEXT NOT NULL,
    operating_system_version TEXT,
    architecture TEXT,
    locale TEXT,
    timezone TEXT,
    country_code VARCHAR(2),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 2. sessions table
CREATE TABLE IF NOT EXISTS telemetry.sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    installation_id UUID NOT NULL REFERENCES telemetry.installations(installation_id) ON DELETE CASCADE,
    session_id UUID NOT NULL,
    application_type TEXT NOT NULL,
    application_version TEXT NOT NULL,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    ended_at TIMESTAMPTZ,
    duration_seconds INTEGER NOT NULL DEFAULT 0,
    active_module TEXT,
    session_status TEXT NOT NULL DEFAULT 'active' CHECK (session_status IN ('active', 'completed', 'expired', 'aborted')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 3. events table
CREATE TABLE IF NOT EXISTS telemetry.events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    installation_id UUID NOT NULL REFERENCES telemetry.installations(installation_id) ON DELETE CASCADE,
    session_id UUID,
    event_name TEXT NOT NULL,
    event_category TEXT NOT NULL,
    module_name TEXT,
    application_type TEXT NOT NULL,
    application_version TEXT NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT now(),
    duration_ms INTEGER,
    success BOOLEAN DEFAULT true,
    error_category TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 4. daily_usage table (pre-aggregated metrics)
CREATE TABLE IF NOT EXISTS telemetry.daily_usage (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    date DATE NOT NULL,
    country_code VARCHAR(2) NOT NULL DEFAULT 'XX',
    application_type TEXT NOT NULL,
    operating_system TEXT NOT NULL,
    application_version TEXT NOT NULL,
    module_name TEXT NOT NULL,
    active_installations INTEGER NOT NULL DEFAULT 0,
    sessions_count INTEGER NOT NULL DEFAULT 0,
    total_duration_seconds BIGINT NOT NULL DEFAULT 0,
    events_count INTEGER NOT NULL DEFAULT 0,
    successful_operations INTEGER NOT NULL DEFAULT 0,
    failed_operations INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (date, country_code, application_type, operating_system, application_version, module_name)
);

-- 5. country_statistics table
CREATE TABLE IF NOT EXISTS telemetry.country_statistics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    country_code VARCHAR(2) NOT NULL,
    date DATE NOT NULL,
    active_installations INTEGER NOT NULL DEFAULT 0,
    new_installations INTEGER NOT NULL DEFAULT 0,
    desktop_installations INTEGER NOT NULL DEFAULT 0,
    web_installations INTEGER NOT NULL DEFAULT 0,
    sessions_count INTEGER NOT NULL DEFAULT 0,
    total_usage_seconds BIGINT NOT NULL DEFAULT 0,
    dominant_locale TEXT,
    locale_distribution JSONB NOT NULL DEFAULT '{}'::jsonb,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (country_code, date)
);

-- 6. performance_metrics table
CREATE TABLE IF NOT EXISTS telemetry.performance_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    installation_id UUID NOT NULL REFERENCES telemetry.installations(installation_id) ON DELETE CASCADE,
    application_type TEXT NOT NULL,
    application_version TEXT NOT NULL,
    operating_system TEXT NOT NULL,
    hardware_class TEXT NOT NULL,
    module_name TEXT,
    metric_name TEXT NOT NULL,
    metric_value DOUBLE PRECISION NOT NULL,
    metric_unit TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 7. crash_reports table
CREATE TABLE IF NOT EXISTS telemetry.crash_reports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_version TEXT NOT NULL,
    module_name TEXT,
    operating_system TEXT NOT NULL,
    architecture TEXT NOT NULL,
    error_category TEXT NOT NULL,
    error_code TEXT,
    sanitized_stack_hash TEXT NOT NULL,
    user_diagnostic_info TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 8. telemetry_consent table
CREATE TABLE IF NOT EXISTS telemetry.telemetry_consent (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    installation_id UUID NOT NULL REFERENCES telemetry.installations(installation_id) ON DELETE CASCADE,
    consent_status TEXT NOT NULL,
    consent_categories JSONB NOT NULL DEFAULT '{}'::jsonb,
    policy_version TEXT NOT NULL,
    changed_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- INDEXES
CREATE INDEX IF NOT EXISTS idx_installations_last_seen ON telemetry.installations(last_seen_at DESC);
CREATE INDEX IF NOT EXISTS idx_installations_country ON telemetry.installations(country_code);
CREATE INDEX IF NOT EXISTS idx_installations_app_type ON telemetry.installations(application_type);

CREATE INDEX IF NOT EXISTS idx_sessions_started_at ON telemetry.sessions(started_at DESC);
CREATE INDEX IF NOT EXISTS idx_sessions_installation ON telemetry.sessions(installation_id);

CREATE INDEX IF NOT EXISTS idx_events_timestamp ON telemetry.events(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_events_category ON telemetry.events(event_category);
CREATE INDEX IF NOT EXISTS idx_events_module ON telemetry.events(module_name);
CREATE INDEX IF NOT EXISTS idx_events_installation ON telemetry.events(installation_id);

CREATE INDEX IF NOT EXISTS idx_daily_usage_date ON telemetry.daily_usage(date DESC);
CREATE INDEX IF NOT EXISTS idx_daily_usage_country ON telemetry.daily_usage(country_code);
CREATE INDEX IF NOT EXISTS idx_daily_usage_module ON telemetry.daily_usage(module_name);

CREATE INDEX IF NOT EXISTS idx_country_stats_date ON telemetry.country_statistics(date DESC);
CREATE INDEX IF NOT EXISTS idx_country_stats_country ON telemetry.country_statistics(country_code);

CREATE INDEX IF NOT EXISTS idx_performance_metric ON telemetry.performance_metrics(metric_name, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_crash_stack_hash ON telemetry.crash_reports(sanitized_stack_hash, created_at DESC);

-- ROW LEVEL SECURITY (RLS) POLICIES
ALTER TABLE telemetry.installations ENABLE ROW LEVEL SECURITY;
ALTER TABLE telemetry.sessions ENABLE ROW LEVEL SECURITY;
ALTER TABLE telemetry.events ENABLE ROW LEVEL SECURITY;
ALTER TABLE telemetry.daily_usage ENABLE ROW LEVEL SECURITY;
ALTER TABLE telemetry.country_statistics ENABLE ROW LEVEL SECURITY;
ALTER TABLE telemetry.performance_metrics ENABLE ROW LEVEL SECURITY;
ALTER TABLE telemetry.crash_reports ENABLE ROW LEVEL SECURITY;
ALTER TABLE telemetry.telemetry_consent ENABLE ROW LEVEL SECURITY;

-- Deny all direct public/anon access to telemetry tables.
-- Public clients MUST NOT read or insert telemetry directly into SQL tables.
-- Only service_role (Edge Functions) can bypass RLS or execute service role policies.

CREATE POLICY service_role_all_installations ON telemetry.installations FOR ALL TO service_role USING (true) WITH CHECK (true);
CREATE POLICY service_role_all_sessions ON telemetry.sessions FOR ALL TO service_role USING (true) WITH CHECK (true);
CREATE POLICY service_role_all_events ON telemetry.events FOR ALL TO service_role USING (true) WITH CHECK (true);
CREATE POLICY service_role_all_daily_usage ON telemetry.daily_usage FOR ALL TO service_role USING (true) WITH CHECK (true);
CREATE POLICY service_role_all_country_statistics ON telemetry.country_statistics FOR ALL TO service_role USING (true) WITH CHECK (true);
CREATE POLICY service_role_all_performance_metrics ON telemetry.performance_metrics FOR ALL TO service_role USING (true) WITH CHECK (true);
CREATE POLICY service_role_all_crash_reports ON telemetry.crash_reports FOR ALL TO service_role USING (true) WITH CHECK (true);
CREATE POLICY service_role_all_telemetry_consent ON telemetry.telemetry_consent FOR ALL TO service_role USING (true) WITH CHECK (true);

-- AUTOMATED RETENTION POLICIES FUNCTION
CREATE OR REPLACE FUNCTION telemetry.cleanup_old_telemetry()
RETURNS void
LANGUAGE plpgsql
SECURITY DEFINER
AS $$
BEGIN
    -- Delete raw events older than 90 days
    DELETE FROM telemetry.events WHERE timestamp < (now() - INTERVAL '90 days');

    -- Delete performance metrics older than 90 days
    DELETE FROM telemetry.performance_metrics WHERE created_at < (now() - INTERVAL '90 days');

    -- Delete crash reports older than 90 days
    DELETE FROM telemetry.crash_reports WHERE created_at < (now() - INTERVAL '90 days');

    -- Delete inactive sessions older than 90 days
    DELETE FROM telemetry.sessions WHERE started_at < (now() - INTERVAL '90 days');
END;
$$;
