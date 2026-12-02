# Developer Guide: Adding Telemetry Events

When adding new telemetry event tracking to UniCraft modules:

1. **Verify No Design Data**: Ensure no file paths, project names, CAD coordinates, or geometry parameters are included in event metadata.
2. **Update Client Whitelist**: If introducing a new metadata key, add it to `get_allowed_keys()` in `unicraft-shared/src/telemetry/allowlist.rs`.
3. **Update Server Whitelist**: Add the key name to `ALLOWED_METADATA_KEYS` in `supabase/functions/telemetry-ingest/index.ts`.
4. **Use Shared API**: Call `unicraft_shared::track_event(...)` or `unicraft_shared::track_operation(...)`.

Example:
```rust
unicraft_shared::track_operation("MCAD", "extrude_boss", 120, true);
```
