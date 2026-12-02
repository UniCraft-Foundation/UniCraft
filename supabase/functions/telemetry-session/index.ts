// UniCraft Telemetry Session Edge Function
// Handles session lifecycle tracking (start, heartbeat, end).

import { serve } from "https://deno.land/std@0.177.0/http/server.ts";
import { createClient } from "https://esm.sh/@supabase/supabase-js@2.7.1";

const corsHeaders = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "authorization, x-client-info, apikey, content-type",
  "Access-Control-Allow-Methods": "POST, OPTIONS",
};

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
    const body = await req.json();
    const { action, installation_id, session_id, application_type, application_version, active_module, duration_seconds } = body;

    if (!installation_id || !session_id) {
      return new Response(JSON.stringify({ error: "Missing required session parameters" }), {
        status: 400,
        headers: { ...corsHeaders, "Content-Type": "application/json" },
      });
    }

    const now = new Date().toISOString();

    if (action === "start") {
      await supabase.from("telemetry.sessions").insert({
        installation_id,
        session_id,
        application_type: application_type || "Desktop",
        application_version: application_version || "0.1.0",
        started_at: now,
        active_module: active_module || "MCAD",
        session_status: "active",
      });
    } else if (action === "end") {
      await supabase.from("telemetry.sessions").update({
        ended_at: now,
        duration_seconds: duration_seconds || 0,
        session_status: "completed",
      }).eq("session_id", session_id);
    } else if (action === "heartbeat") {
      await supabase.from("telemetry.sessions").update({
        duration_seconds: duration_seconds || 0,
        active_module: active_module || "MCAD",
      }).eq("session_id", session_id);
    }

    // Update installation last_seen_at
    await supabase.from("telemetry.installations").update({
      last_seen_at: now,
    }).eq("installation_id", installation_id);

    return new Response(JSON.stringify({ success: true, action }), {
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
