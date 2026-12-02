// UniCraft Telemetry Ingestion Edge Function
// Handles batch event ingestion with strict metadata allowlist validation.

import { serve } from "https://deno.land/std@0.177.0/http/server.ts";
import { createClient } from "https://esm.sh/@supabase/supabase-js@2.7.1";

const corsHeaders = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "authorization, x-client-info, apikey, content-type",
  "Access-Control-Allow-Methods": "POST, OPTIONS",
};

// Strict Metadata Allowlist: Only predefined key names are permitted.
// Any arbitrary JSON key not explicitly listed here will be stripped prior to storage.
const ALLOWED_METADATA_KEYS = new Set([
  "sketch_tool",
  "extrusion_depth_bucket",
  "boolean_op_type",
  "fillet_count_bucket",
  "chamfer_count_bucket",
  "assembly_component_count_bucket",
  "mesh_element_count_bucket",
  "solver_type",
  "solver_converged",
  "schematic_sheet_count_bucket",
  "pcb_layer_count",
  "drc_error_count",
  "erc_error_count",
  "cam_toolpath_strategy",
  "visualization_type",
  "data_point_count_bucket",
  "workflow_source",
  "workflow_dest",
  "workflow_success",
  "page_category",
  "platform_download_selected",
  "download_type",
  "doc_section",
  "browser_engine",
  "language_preference",
  "hardware_class",
  "fps_bucket",
  "memory_usage_bucket",
  "startup_duration_bucket",
  "error_category",
]);

// Helper to sanitize metadata
function sanitizeMetadata(rawMetadata: Record<string, unknown> | undefined): Record<string, unknown> {
  if (!rawMetadata || typeof rawMetadata !== "object") {
    return {};
  }
  const clean: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(rawMetadata)) {
    if (ALLOWED_METADATA_KEYS.has(key)) {
      // Ensure values are primitives or coarse buckets
      if (typeof value === "string" || typeof value === "number" || typeof value === "boolean") {
        clean[key] = value;
      }
    }
  }
  return clean;
}

serve(async (req) => {
  if (req.method === "OPTIONS") {
    return new Response("ok", { headers: corsHeaders });
  }

  try {
    const supabaseUrl = Deno.env.get("SUPABASE_URL") ?? "https://ooynbkvqxulzpueglhle.supabase.co";
    const supabaseServiceKey = Deno.env.get("SUPABASE_SERVICE_ROLE_KEY");

    if (!supabaseServiceKey) {
      return new Response(JSON.stringify({ error: "Missing server configuration" }), {
        status: 500,
        headers: { ...corsHeaders, "Content-Type": "application/json" },
      });
    }

    const supabase = createClient(supabaseUrl, supabaseServiceKey);

    // Limit payload size (1MB max)
    const contentLength = parseInt(req.headers.get("content-length") || "0", 10);
    if (contentLength > 1024 * 1024) {
      return new Response(JSON.stringify({ error: "Payload exceeds 1MB limit" }), {
        status: 413,
        headers: { ...corsHeaders, "Content-Type": "application/json" },
      });
    }

    const body = await req.json();
    const { installation_id, application_type, application_version, build_channel, operating_system, locale, country_code, events, consent_status } = body;

    if (!installation_id || !events || !Array.isArray(events)) {
      return new Response(JSON.stringify({ error: "Invalid payload format" }), {
        status: 400,
        headers: { ...corsHeaders, "Content-Type": "application/json" },
      });
    }

    if (consent_status === "disabled") {
      return new Response(JSON.stringify({ status: "ignored_due_to_consent_disabled" }), {
        status: 200,
        headers: { ...corsHeaders, "Content-Type": "application/json" },
      });
    }

    // Infer country code from Cloudflare/CDN header if not explicitly provided
    const clientCountry = country_code || req.headers.get("cf-ipcountry") || req.headers.get("x-country") || null;
    const cleanCountry = clientCountry && clientCountry.length === 2 && clientCountry !== "XX" ? clientCountry.toUpperCase() : null;

    // 1. Upsert installation record
    const { error: instError } = await supabase.rpc("upsert_installation_helper", {
      p_installation_id: installation_id,
      p_app_type: application_type || "Desktop",
      p_app_version: application_version || "0.1.0",
      p_build_channel: build_channel || "stable",
      p_os: operating_system || "Unknown",
      p_locale: locale || "en-US",
      p_country_code: cleanCountry,
      p_consent_status: consent_status || "enabled",
    }).catch(async () => {
      // Fallback direct SQL insert via service role if RPC is missing
      return await supabase.from("telemetry.installations").upsert({
        installation_id,
        application_type: application_type || "Desktop",
        application_version: application_version || "0.1.0",
        build_channel: build_channel || "stable",
        operating_system: operating_system || "Unknown",
        locale: locale || "en-US",
        country_code: cleanCountry,
        consent_status: consent_status || "enabled",
        last_seen_at: new Date().toISOString(),
      }, { onConflict: "installation_id" });
    });

    if (instError) {
      console.error("Installation record error:", instError);
    }

    // 2. Prepare event records
    const eventRecords = events.map((ev: any) => ({
      installation_id,
      session_id: ev.session_id || null,
      event_name: ev.event_name,
      event_category: ev.event_category || "general",
      module_name: ev.module_name || "core",
      application_type: application_type || "Desktop",
      application_version: application_version || "0.1.0",
      timestamp: ev.timestamp || new Date().toISOString(),
      duration_ms: typeof ev.duration_ms === "number" ? ev.duration_ms : null,
      success: typeof ev.success === "boolean" ? ev.success : true,
      error_category: ev.error_category || null,
      metadata: sanitizeMetadata(ev.metadata),
    }));

    // 3. Batch insert events
    const { error: insertError } = await supabase.from("telemetry.events").insert(eventRecords);

    if (insertError) {
      console.error("Event insertion error:", insertError);
      return new Response(JSON.stringify({ error: "Failed to store events", details: insertError.message }), {
        status: 500,
        headers: { ...corsHeaders, "Content-Type": "application/json" },
      });
    }

    return new Response(JSON.stringify({ success: true, processed: eventRecords.length }), {
      status: 200,
      headers: { ...corsHeaders, "Content-Type": "application/json" },
    });
  } catch (err: any) {
    return new Response(JSON.stringify({ error: err.message }), {
      status: 500,
      headers: { ...corsHeaders, "Content-Type": "application/json" },
    });
  }
});
