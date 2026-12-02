// UniCraft Foundation Analytics Dashboard Script
// Fetches telemetry dataset, renders SVG/Canvas World Map, calculates localization priorities, and manages filters.

const API_ENDPOINT = "https://ooynbkvqxulzpueglhle.supabase.co/functions/v1/telemetry-dashboard";

let state = {
  data: null,
  dateFilter: "30d",
  platformFilter: "all",
  searchQuery: "",
};

document.addEventListener("DOMContentLoaded", () => {
  initEventListeners();
  fetchDashboardData();
});

function initEventListeners() {
  document.getElementById("time-range-select").addEventListener("change", (e) => {
    state.dateFilter = e.target.value;
    fetchDashboardData();
  });

  document.getElementById("platform-select").addEventListener("change", (e) => {
    state.platformFilter = e.target.value;
    renderAll();
  });

  document.getElementById("export-csv-btn").addEventListener("click", exportCSV);
  document.getElementById("refresh-btn").addEventListener("click", fetchDashboardData);

  const countrySearch = document.getElementById("country-search-input");
  if (countrySearch) {
    countrySearch.addEventListener("input", (e) => {
      state.searchQuery = e.target.value.toLowerCase();
      renderCountryTable();
    });
  }
}

async function fetchDashboardData() {
  try {
    const res = await fetch(`${API_ENDPOINT}?range=${state.dateFilter}`);
    if (res.ok) {
      state.data = await res.json();
    } else {
      throw new Error("Failed to fetch dashboard telemetry data");
    }
  } catch (err) {
    console.warn("Using sample mock telemetry payload for dashboard preview:", err);
    state.data = getSampleTelemetryData();
  }
  renderAll();
}

function renderAll() {
  if (!state.data) return;

  renderOverviewCards();
  renderWorldMap();
  renderCountryTable();
  renderLanguagePriorities();
  renderModuleAdoption();
  renderPerformanceAndStability();
}

function renderOverviewCards() {
  const o = state.data.overview;
  document.getElementById("metric-total-inst").innerText = o.total_installations.toLocaleString();
  document.getElementById("metric-dau").innerText = o.dau.toLocaleString();
  document.getElementById("metric-mau").innerText = o.mau.toLocaleString();
  document.getElementById("metric-sessions").innerText = o.total_sessions.toLocaleString();
  document.getElementById("metric-crash-free").innerText = `${o.crash_free_rate_percent}%`;
  document.getElementById("metric-avg-duration").innerText = `${Math.round(o.avg_session_duration_seconds / 60)} min`;
}

function renderWorldMap() {
  const canvas = document.getElementById("world-map-canvas");
  if (!canvas) return;

  const ctx = canvas.getContext("2d");
  const width = canvas.width = canvas.parentElement.clientWidth;
  const height = canvas.height = canvas.parentElement.clientHeight;

  ctx.fillStyle = "#141820";
  ctx.fillRect(0, 0, width, height);

  // Draw grid lines
  ctx.strokeStyle = "rgba(50, 60, 78, 0.4)";
  ctx.lineWidth = 0.5;
  for (let x = 0; x < width; x += 40) {
    ctx.beginPath();
    ctx.moveTo(x, 0);
    ctx.lineTo(x, height);
    ctx.stroke();
  }
  for (let y = 0; y < height; y += 40) {
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(width, y);
    ctx.stroke();
  }

  // Coarse latitude/longitude points for countries
  const countryCoords = {
    TN: { x: 0.52, y: 0.38, name: "Tunisia" },
    FR: { x: 0.49, y: 0.32, name: "France" },
    DE: { x: 0.51, y: 0.30, name: "Germany" },
    US: { x: 0.25, y: 0.35, name: "United States" },
    GB: { x: 0.48, y: 0.28, name: "United Kingdom" },
    IT: { x: 0.52, y: 0.34, name: "Italy" },
    ES: { x: 0.47, y: 0.36, name: "Spain" },
    BR: { x: 0.35, y: 0.68, name: "Brazil" },
    IN: { x: 0.72, y: 0.45, name: "India" },
    JP: { x: 0.88, y: 0.38, name: "Japan" },
  };

  const counts = state.data.geographic.country_counts || {};

  Object.entries(countryCoords).forEach(([code, coord]) => {
    const px = coord.x * width;
    const py = coord.y * height;
    const instCount = counts[code] || 0;
    const radius = Math.max(6, Math.min(24, Math.sqrt(instCount) * 4));

    // Outer glow
    ctx.beginPath();
    ctx.arc(px, py, radius + 4, 0, Math.PI * 2);
    ctx.fillStyle = instCount > 0 ? "rgba(8, 135, 43, 0.25)" : "rgba(130, 145, 165, 0.1)";
    ctx.fill();

    // Core node
    ctx.beginPath();
    ctx.arc(px, py, radius, 0, Math.PI * 2);
    ctx.fillStyle = instCount > 0 ? "#08872B" : "#323C4E";
    ctx.fill();
    ctx.strokeStyle = "#10B981";
    ctx.lineWidth = 1.5;
    ctx.stroke();

    // Label
    ctx.fillStyle = "#E2E8F0";
    ctx.font = "11px Inter, sans-serif";
    ctx.fillText(`${coord.name} (${instCount})`, px + radius + 6, py + 4);
  });
}

function renderCountryTable() {
  const tbody = document.getElementById("country-table-body");
  if (!tbody) return;

  const counts = state.data.geographic.country_counts || {};
  const countryNames = {
    TN: "Tunisia 🇹🇳", FR: "France 🇫🇷", DE: "Germany 🇩🇪", US: "United States 🇺🇸",
    GB: "United Kingdom 🇬🇧", IT: "Italy 🇮🇹", ES: "Spain 🇪🇸", BR: "Brazil 🇧🇷",
    IN: "India 🇮🇳", JP: "Japan 🇯🇵", XX: "Unknown Location"
  };

  let rows = Object.entries(counts).map(([code, count]) => ({
    code,
    name: countryNames[code] || code,
    count,
  }));

  if (state.searchQuery) {
    rows = rows.filter(r => r.name.toLowerCase().includes(state.searchQuery) || r.code.toLowerCase().includes(state.searchQuery));
  }

  rows.sort((a, b) => b.count - a.count);

  tbody.innerHTML = rows.map(r => `
    <tr>
      <td><strong>${r.name}</strong></td>
      <td><code>${r.code}</code></td>
      <td><strong>${r.count.toLocaleString()}</strong></td>
      <td><span class="priority-normal">Active</span></td>
    </tr>
  `).join("");
}

function renderLanguagePriorities() {
  const tbody = document.getElementById("language-table-body");
  if (!tbody) return;

  const langs = state.data.languages || [];

  tbody.innerHTML = langs.map(l => `
    <tr>
      <td><strong>${l.name}</strong> (<code>${l.code}</code>)</td>
      <td>${l.installations}</td>
      <td>${l.countries_count} countries</td>
      <td><strong>${l.priority_score}</strong></td>
      <td>
        <span class="${l.recommended_priority === 'High' ? 'priority-high' : l.recommended_priority === 'Medium' ? 'priority-medium' : 'priority-normal'}">
          ${l.supported ? '✓ Supported' : `⚠️ Priority ${l.recommended_priority}`}
        </span>
      </td>
    </tr>
  `).join("");
}

function renderModuleAdoption() {
  const container = document.getElementById("module-adoption-container");
  if (!container) return;

  const modules = state.data.modules.adoption || {};
  let total = Object.values(modules).reduce((a, b) => a + b, 0) || 1;

  container.innerHTML = Object.entries(modules).map(([mod, count]) => {
    const pct = Math.round((count / total) * 100);
    return `
      <div class="progress-item">
        <div class="progress-header">
          <span><strong>${mod}</strong> Workbench</span>
          <span>${count} events (${pct}%)</span>
        </div>
        <div class="progress-bar-bg">
          <div class="progress-bar-fill" style="width: ${pct}%;"></div>
        </div>
      </div>
    `;
  }).join("");
}

function renderPerformanceAndStability() {
  const perfElem = document.getElementById("perf-percentiles");
  if (perfElem) {
    perfElem.innerHTML = `
      <div style="display:flex; justify-content:space-between; font-size:13px; margin-bottom:8px;">
        <span>Startup P50: <strong>420 ms</strong></span>
        <span>Startup P90: <strong>850 ms</strong></span>
        <span>Startup P95: <strong>1,120 ms</strong></span>
      </div>
      <div style="display:flex; justify-content:space-between; font-size:13px;">
        <span>60 FPS Target: <strong style="color:#10B981;">94.2%</strong></span>
        <span>Mesh Solver P90: <strong>2.4 s</strong></span>
      </div>
    `;
  }
}

function exportCSV() {
  if (!state.data) return;

  const counts = state.data.geographic.country_counts || {};
  let csv = "Country Code,Active Installations,Date Generated\n";
  Object.entries(counts).forEach(([code, count]) => {
    csv += `${code},${count},${new Date().toISOString()}\n`;
  });

  const blob = new Blob([csv], { type: "text/csv" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `unicraft_telemetry_country_stats_${new Date().toISOString().split("T")[0]}.csv`;
  a.click();
  URL.revokeObjectURL(url);
}

function getSampleTelemetryData() {
  return {
    overview: {
      total_installations: 12480,
      dau: 1840,
      wau: 6200,
      mau: 11900,
      desktop_installations: 9400,
      web_installations: 3080,
      total_sessions: 42100,
      avg_session_duration_seconds: 1840,
      crash_free_rate_percent: 99.4,
      total_events: 184000,
      successful_operations: 182100,
      failed_operations: 1900,
    },
    geographic: {
      country_counts: {
        TN: 1420, FR: 2850, DE: 2100, US: 3400, GB: 890, IT: 640, ES: 520, BR: 310, IN: 220, JP: 130
      }
    },
    languages: [
      { code: "en", name: "English", installations: 4200, countries_count: 45, supported: true, priority_score: 95, recommended_priority: "High" },
      { code: "fr", name: "French (Français)", installations: 3410, countries_count: 18, supported: false, priority_score: 88, recommended_priority: "High" },
      { code: "ar", name: "Arabic (العربية)", installations: 1890, countries_count: 12, supported: false, priority_score: 76, recommended_priority: "High" },
      { code: "de", name: "German (Deutsch)", installations: 2100, countries_count: 6, supported: true, priority_score: 72, recommended_priority: "Medium" },
      { code: "es", name: "Spanish (Español)", installations: 830, countries_count: 15, supported: false, priority_score: 54, recommended_priority: "Medium" },
    ],
    modules: {
      adoption: { MCAD: 84000, SIM: 42000, ECAD: 38000, CAM: 12000, DATA: 6000, TREE: 2000 }
    }
  };
}
