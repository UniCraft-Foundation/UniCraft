// UniCraft Website & Telemetry Integration Script
// Privacy-first, cookie-less website telemetry and consent banner.

(function () {
  const SUPABASE_INGEST_URL = "https://ooynbkvqxulzpueglhle.supabase.co/functions/v1/telemetry-ingest";
  const CONSENT_KEY = "unicraft_website_telemetry_consent";
  const INSTALLATION_ID_KEY = "unicraft_web_installation_id";

  function generateUUID() {
    return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function (c) {
      const r = Math.random() * 16 | 0;
      const v = c === 'x' ? r : (r & 0x3 | 0x8);
      return v.toString(16);
    });
  }

  function getInstallationId() {
    let id = localStorage.getItem(INSTALLATION_ID_KEY);
    if (!id) {
      id = generateUUID();
      localStorage.setItem(INSTALLATION_ID_KEY, id);
    }
    return id;
  }

  function getConsentStatus() {
    return localStorage.getItem(CONSENT_KEY) || "prompt";
  }

  function setConsentStatus(status) {
    localStorage.setItem(CONSENT_KEY, status);
    hideBanner();
    if (status === "enabled") {
      trackPageView();
    }
  }

  function showBanner() {
    if (document.getElementById("telemetry-consent-banner")) return;
    const banner = document.createElement("div");
    banner.id = "telemetry-consent-banner";
    banner.style.cssText = `
      position: fixed;
      bottom: 20px;
      left: 20px;
      right: 20px;
      max-width: 680px;
      margin: 0 auto;
      background: #181C24;
      border: 1px solid #08872B;
      border-radius: 8px;
      padding: 16px 20px;
      color: #E2E8F0;
      font-family: 'Inter', sans-serif;
      box-shadow: 0 10px 25px rgba(0,0,0,0.5);
      z-index: 9999;
      display: flex;
      flex-direction: column;
      gap: 12px;
    `;
    banner.innerHTML = `
      <div style="font-weight: 600; color: #08872B; font-size: 14px;">ANONYMOUS ANALYTICS & PRIVACY</div>
      <div style="font-size: 13px; color: #A0AEC0; line-height: 1.4;">
        UniCraft uses anonymous, cookie-less telemetry to measure website adoption and prioritize future language translations. No personal data or search queries are collected.
      </div>
      <div style="display: flex; gap: 10px; justify-content: flex-end;">
        <button id="telemetry-deny-btn" style="background: #2D3748; color: #CBD5E0; border: none; padding: 8px 14px; border-radius: 4px; cursor: pointer; font-size: 12px; font-weight: 500;">Disable</button>
        <button id="telemetry-accept-btn" style="background: #08872B; color: #FFF; border: none; padding: 8px 16px; border-radius: 4px; cursor: pointer; font-size: 12px; font-weight: 600;">Enable Anonymous Analytics</button>
      </div>
    `;
    document.body.appendChild(banner);

    document.getElementById("telemetry-accept-btn").addEventListener("click", () => setConsentStatus("enabled"));
    document.getElementById("telemetry-deny-btn").addEventListener("click", () => setConsentStatus("disabled"));
  }

  function hideBanner() {
    const banner = document.getElementById("telemetry-consent-banner");
    if (banner) banner.remove();
  }

  function sendTelemetry(eventName, category, metadata = {}) {
    if (getConsentStatus() !== "enabled") return;

    const payload = {
      installation_id: getInstallationId(),
      application_type: "Website",
      application_version: "0.1.0",
      operating_system: "Web",
      locale: navigator.language || "en-US",
      consent_status: "enabled",
      events: [
        {
          event_name: eventName,
          event_category: category,
          module_name: "website",
          timestamp: new Date().toISOString(),
          metadata: metadata,
        }
      ]
    };

    fetch(SUPABASE_INGEST_URL, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    }).catch(() => {});
  }

  function trackPageView() {
    sendTelemetry("page_view", "navigation", {
      page_category: location.hash || "home",
      browser_engine: navigator.userAgent.includes("Chrome") ? "Chromium" : navigator.userAgent.includes("Firefox") ? "Firefox" : "WebKit",
      language_preference: navigator.language || "en-US",
    });
  }

  document.addEventListener("DOMContentLoaded", function () {
    const consent = getConsentStatus();
    if (consent === "prompt") {
      showBanner();
    } else if (consent === "enabled") {
      trackPageView();
    }

    // Download button click tracking
    document.querySelectorAll("a[href='#downloads'], a[href*='download']").forEach(btn => {
      btn.addEventListener("click", () => {
        sendTelemetry("download_click", "engagement", {
          platform_download_selected: "Desktop",
          download_type: "installer",
        });
      });
    });
  });
})();
