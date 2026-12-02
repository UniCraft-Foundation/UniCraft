# UniCraft Telemetry System Architecture

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                    UniCraft Ecosystem                       │
│  ┌──────────────────┐  ┌──────────────────┐  ┌───────────┐  │
│  │  Desktop App     │  │  Website         │  │ Web App   │  │
│  │ (Rust Engine)    │  │ (JavaScript)     │  │ (WASM)    │  │
│  └────────┬─────────┘  └────────┬─────────┘  └─────┬─────┘  │
└───────────┼─────────────────────┼──────────────────┼────────┘
            │                     │                  │
            └─────────────────────┼──────────────────┘
                                  ▼
                     ┌─────────────────────────┐
                     │ Supabase Edge Functions │
                     │  - telemetry-ingest     │
                     │  - telemetry-session    │
                     │  - telemetry-country    │
                     │  - telemetry-aggregate  │
                     │  - telemetry-dashboard  │
                     └────────────┬────────────┘
                                  ▼
                   ┌─────────────────────────────┐
                   │ Supabase PostgreSQL Schema  │
                   │ (telemetry.installations,   │
                   │  telemetry.events,          │
                   │  telemetry.country_stats)   │
                   └──────────────┬──────────────┘
                                  ▼
                    ┌───────────────────────────┐
                    │ UniCraft Foundation Admin │
                    │ Analytics Dashboard       │
                    └───────────────────────────┘
```

## Core Components

1. **Client Engine (`unicraft-shared/src/telemetry`)**:
   - Thread-safe global event logger.
   - Strict metadata filter (`allowlist.rs`).
   - Bounded disk buffer queue (`buffer.rs`, max 1000 events, 14-day expiry).
   - Exponential backoff batch uploader (`uploader.rs`).
2. **Supabase Ingestion Edge Function (`telemetry-ingest`)**:
   - Validates JSON payload and enforces 1MB limit.
   - Enforces server-side metadata key whitelist.
   - Discards raw IP addresses.
3. **Foundation Admin Dashboard (`website/admin/dashboard.html`)**:
   - Interactive SVG World Map.
   - Language Localization Priority Engine.
   - Module workflow adoption metrics.
