# UniCraft Telemetry & Privacy Policy

## Our Privacy Principles

UniCraft is built on open-source engineering principles. We respect engineering intellectual property and user privacy.

1. **No Engineering Data Collection**: UniCraft **never** collects, transmits, or stores CAD geometry, sketch constraints, PCB netlists, mesh coordinates, simulation datasets, project names, file names, or file paths.
2. **First-Launch Consent**: Optional usage telemetry is strictly opt-in or configurable during first launch.
3. **No Hardware Fingerprinting**: Installation identifiers are locally generated random UUIDs that users can reset or rotate at any time from Central Settings.
4. **Metadata Whitelisting**: Client and server-side Edge Functions validate every event against a strict allowlist. Non-whitelisted keys are automatically discarded.
5. **Transient Edge Country Resolution**: IP addresses are processed transiently at the Edge Function boundary to resolve country codes (ISO 3166-1 alpha-2) and are immediately discarded. Raw IP addresses are **never** saved to database logs.

## Consent Management

Users can modify telemetry consent at any time in **Central Settings → Privacy & Telemetry**:
- **Enable Anonymous Telemetry**: Allows collection of anonymous module usage and performance metrics.
- **Disable Telemetry**: Immediately halts all event queuing and transmission.
- **Rotate Installation ID**: Replaces local UUID with a fresh random ID.
- **Request Telemetry Deletion**: Triggers server-side deletion of records associated with the installation ID.

---
*UniCraft Foundation Privacy Committee*
