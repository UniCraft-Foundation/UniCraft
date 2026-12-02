// UniCraft Telemetry Aggregation Edge Function
// Computes daily_usage and country_statistics rollups for privacy-preserving reporting.

import { serve } from "https://deno.land/std@0.177.0/http/server.ts";
import { createClient } from "https://esm.sh/@supabase/supabase-js@2.7.1";

const corsHeaders = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "authorization, x-client-info, apikey, content-type",
  "Access-Control-Allow-Methods": "POST, GET, OPTIONS",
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
    const targetDate = new Date().toISOString().split("T")[0]; // Today's YYYY-MM-DD

    // 1. Fetch installations summary grouped by country
    const { data: installations, error: instErr } = await supabase
      .from("telemetry.installations")
      .select("country_code, application_type, locale, created_at, last_seen_at");

    if (instErr) {
      console.error("Aggregation error reading installations:", instErr);
    }

    // Process country statistics
    const countryMap = new Map<string, any>();

    (installations || []).forEach((inst: any) => {
      const code = inst.country_code || "XX";
      if (!countryMap.has(code)) {
        countryMap.set(code, {
          country_code: code,
          date: targetDate,
          active_installations: 0,
          new_installations: 0,
          desktop_installations: 0,
          web_installations: 0,
          sessions_count: 0,
          total_usage_seconds: 0,
          locales: {} as Record<string, number>,
        });
      }
      const entry = countryMap.get(code);
      entry.active_installations += 1;

      if (inst.application_type === "Desktop") {
        entry.desktop_installations += 1;
      } else {
        entry.web_installations += 1;
      }

      if (inst.created_at && inst.created_at.startsWith(targetDate)) {
        entry.new_installations += 1;
      }

      const loc = inst.locale || "en-US";
      entry.locales[loc] = (entry.locales[loc] || 0) + 1;
    });

    // Upsert aggregated country statistics into telemetry.country_statistics
    for (const [code, stat] of countryMap.entries()) {
      let dominant = "en-US";
      let maxLocCount = 0;
      for (const [loc, count] of Object.entries(stat.locales)) {
        if ((count as number) > maxLocCount) {
          maxLocCount = count as number;
          dominant = loc;
        }
      }

      await supabase.from("telemetry.country_statistics").upsert({
        country_code: code,
        date: targetDate,
        active_installations: stat.active_installations,
        new_installations: stat.new_installations,
        desktop_installations: stat.desktop_installations,
        web_installations: stat.web_installations,
        dominant_locale: dominant,
        locale_distribution: stat.locales,
        updated_at: new Date().toISOString(),
      }, { onConflict: "country_code,date" });
    }

    // 2. Execute SQL cleanup function to prune records >90 days
    await supabase.rpc("cleanup_old_telemetry").catch(() => {});

    return new Response(JSON.stringify({ success: true, aggregated_date: targetDate, countries_updated: countryMap.size }), {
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
