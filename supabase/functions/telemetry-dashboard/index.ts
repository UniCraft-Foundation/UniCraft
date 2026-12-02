// UniCraft Foundation Analytics Dashboard Edge Function
// Privileged API serving aggregated data, geographic maps, language rankings, and metrics for Foundation admins.

import { serve } from "https://deno.land/std@0.177.0/http/server.ts";
import { createClient } from "https://esm.sh/@supabase/supabase-js@2.7.1";

const corsHeaders = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "authorization, x-client-info, apikey, content-type",
  "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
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

    // 1. Fetch Total & Active Installations
    const { data: installations } = await supabase
      .from("telemetry.installations")
      .select("installation_id, country_code, application_type, operating_system, locale, created_at, last_seen_at");

    const instList = installations || [];
    const total_installations = instList.length;

    const now = new Date().getTime();
    const oneDayMs = 24 * 60 * 60 * 1000;
    const sevenDaysMs = 7 * oneDayMs;
    const thirtyDaysMs = 30 * oneDayMs;

    let dau = 0, wau = 0, mau = 0;
    let desktop_count = 0, web_count = 0;

    const countryCounts: Record<string, number> = {};
    const languageCounts: Record<string, number> = {};
    const countryLanguageMap: Record<string, Record<string, number>> = {};
    const osCounts: Record<string, number> = {};

    instList.forEach((inst: any) => {
      const lastSeenTime = new Date(inst.last_seen_at).getTime();
      const diff = now - lastSeenTime;

      if (diff <= oneDayMs) dau += 1;
      if (diff <= sevenDaysMs) wau += 1;
      if (diff <= thirtyDaysMs) mau += 1;

      if (inst.application_type === "Desktop") desktop_count += 1;
      else web_count += 1;

      const cc = inst.country_code || "XX";
      countryCounts[cc] = (countryCounts[cc] || 0) + 1;

      const loc = (inst.locale || "en").split("-")[0].toLowerCase();
      languageCounts[loc] = (languageCounts[loc] || 0) + 1;

      if (!countryLanguageMap[cc]) countryLanguageMap[cc] = {};
      countryLanguageMap[cc][loc] = (countryLanguageMap[cc][loc] || 0) + 1;

      const os = inst.operating_system || "Unknown";
      osCounts[os] = (osCounts[os] || 0) + 1;
    });

    // 2. Fetch Sessions statistics
    const { data: sessions } = await supabase
      .from("telemetry.sessions")
      .select("duration_seconds, active_module, session_status");

    const sessionList = sessions || [];
    const total_sessions = sessionList.length;
    let total_duration = 0;
    let crash_free_sessions = 0;

    sessionList.forEach((s: any) => {
      total_duration += s.duration_seconds || 0;
      if (s.session_status !== "aborted") crash_free_sessions += 1;
    });

    const crash_free_rate = total_sessions > 0 ? (crash_free_sessions / total_sessions) * 100 : 100.0;
    const avg_session_duration = total_sessions > 0 ? Math.round(total_duration / total_sessions) : 0;

    // 3. Fetch Events & Module adoption stats
    const { data: events } = await supabase
      .from("telemetry.events")
      .select("event_name, event_category, module_name, success, duration_ms, metadata");

    const eventList = events || [];
    const moduleUsage: Record<string, number> = {
      MCAD: 0, SIM: 0, ECAD: 0, CAM: 0, DATA: 0, TREE: 0,
    };
    const crossModuleTransitions: Record<string, number> = {};

    let successful_ops = 0, failed_ops = 0;

    eventList.forEach((ev: any) => {
      const mod = (ev.module_name || "MCAD").toUpperCase();
      if (moduleUsage[mod] !== undefined) {
        moduleUsage[mod] += 1;
      } else {
        moduleUsage[mod] = 1;
      }

      if (ev.success === false) failed_ops += 1;
      else successful_ops += 1;

      if (ev.event_name === "module_transition") {
        const src = ev.metadata?.workflow_source || "MCAD";
        const dst = ev.metadata?.workflow_dest || "SIM";
        const key = `${src} -> ${dst}`;
        crossModuleTransitions[key] = (crossModuleTransitions[key] || 0) + 1;
      }
    });

    // 4. Calculate Language Localization Priority Scores
    // Score Formula: (Active Installations * 3.0) + (Country Spread * 5.0) + (Demand Weight * 2.0)
    const supportedLanguages = new Set(["en", "english"]);
    const languagePriorities: any[] = [];

    const languageNames: Record<string, string> = {
      en: "English",
      fr: "French (Français)",
      ar: "Arabic (العربية)",
      de: "German (Deutsch)",
      es: "Spanish (Español)",
      it: "Italian (Italiano)",
      pt: "Portuguese (Português)",
      ja: "Japanese (日本語)",
      zh: "Chinese (中文)",
      ru: "Russian (Русский)",
      tn: "Tunisian Arabic",
    };

    for (const [lang, count] of Object.entries(languageCounts)) {
      let countrySpread = 0;
      for (const [cc, langs] of Object.entries(countryLanguageMap)) {
        if (langs[lang]) countrySpread += 1;
      }

      const isSupported = supportedLanguages.has(lang);
      const score = Math.round((count * 3.0) + (countrySpread * 5.0) + (isSupported ? 0 : 20));

      languagePriorities.push({
        code: lang,
        name: languageNames[lang] || lang.toUpperCase(),
        installations: count,
        countries_count: countrySpread,
        supported: isSupported,
        priority_score: score,
        recommended_priority: score > 50 ? "High" : score > 20 ? "Medium" : "Normal",
      });
    }

    languagePriorities.sort((a, b) => b.priority_score - a.priority_score);

    // 5. Construct final dashboard dataset
    const dashboardData = {
      overview: {
        total_installations,
        dau,
        wau,
        mau,
        desktop_installations: desktop_count,
        web_installations: web_count,
        total_sessions,
        avg_session_duration_seconds: avg_session_duration,
        crash_free_rate_percent: parseFloat(crash_free_rate.toFixed(2)),
        total_events: eventList.length,
        successful_operations: successful_ops,
        failed_operations: failed_ops,
      },
      geographic: {
        country_counts: countryCounts,
        country_languages: countryLanguageMap,
      },
      languages: languagePriorities,
      modules: {
        adoption: moduleUsage,
        cross_module_workflows: crossModuleTransitions,
      },
      operating_systems: osCounts,
      generated_at: new Date().toISOString(),
    };

    return new Response(JSON.stringify(dashboardData), {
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
