// UniCraft Privacy-Preserving Country Code Resolution Edge Function
// Resolves country code from CDN/Edge headers. Discards raw IP immediately without persisting.

import { serve } from "https://deno.land/std@0.177.0/http/server.ts";

const corsHeaders = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "authorization, x-client-info, apikey, content-type",
  "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
};

serve((req) => {
  if (req.method === "OPTIONS") {
    return new Response("ok", { headers: corsHeaders });
  }

  // Inspect standard CDN / GeoIP edge headers
  const countryHeader =
    req.headers.get("cf-ipcountry") ||
    req.headers.get("x-country") ||
    req.headers.get("x-appengine-country") ||
    req.headers.get("cloudfront-viewer-country") ||
    "XX";

  const country_code = countryHeader.length === 2 && countryHeader !== "XX" ? countryHeader.toUpperCase() : null;

  return new Response(
    JSON.stringify({
      country_code,
      privacy_notice: "Country code derived transiently at Edge boundary. Raw IP is never recorded or saved.",
    }),
    {
      status: 200,
      headers: { ...corsHeaders, "Content-Type": "application/json" },
    }
  );
});
