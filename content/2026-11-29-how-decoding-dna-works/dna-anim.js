// Colocated interactive JS animation for Interactive 3: Dephasing Choir & Signal Decay
const mount = document.getElementById("gd-dephasing-app");

if (mount) {
  const STRAND_COUNT = 40;
  const MAX_CYCLE = 350;

  // Deterministic pseudo-random error thresholds for each strand so scrubbing is reproducible
  const strandEvents = Array.from({ length: STRAND_COUNT }, (_, idx) => {
    const seed = (idx + 1) * 2654435761;
    const u1 = ((seed ^ (seed >>> 13)) >>> 0) / 4294967295;
    const u2 = (((seed * 31) ^ (seed >>> 7)) >>> 0) / 4294967295;
    const expWait1 = -Math.log(Math.max(0.001, 1 - u1 * 0.985));
    const expWait2 = expWait1 + -Math.log(Math.max(0.001, 1 - u2 * 0.985));
    const dir = idx % 3 === 0 ? 1 : -1;
    return { expWait1, expWait2, dir };
  });

  const choirEl = mount.querySelector("[data-choir]");
  const cycleSlider = mount.querySelector("[data-cycle-slider]");
  const rateSlider = mount.querySelector("[data-rate-slider]");
  const cycleValEl = mount.querySelector("[data-cycle-val]");
  const rateValEl = mount.querySelector("[data-rate-val]");
  const formulaEl = mount.querySelector("[data-formula]");
  const breakdownEl = mount.querySelector("[data-breakdown]");
  const mSync = mount.querySelector("[data-m-sync]");
  const mLag = mount.querySelector("[data-m-lag]");
  const mLead = mount.querySelector("[data-m-lead]");
  const pixelEl = mount.querySelector("[data-pixel]");
  const pixelTitleEl = mount.querySelector("[data-pixel-title]");
  const pixelDescEl = mount.querySelector("[data-pixel-desc]");
  const playBtn = mount.querySelector("[data-play]");
  const resetBtn = mount.querySelector("[data-reset]");
  const canvas = mount.querySelector("[data-curve]");
  const ctx = canvas.getContext("2d");

  const strandEls = [];
  for (let i = 0; i < STRAND_COUNT; i++) {
    const cell = document.createElement("div");
    cell.className = "gd-singer gd-sync";
    cell.textContent = "A";
    choirEl.appendChild(cell);
    strandEls.push(cell);
  }

  let cycle = 150;
  let rate = 0.003;
  let playing = false;
  let inView = true;
  let rafId = null;
  let lastTs = 0;

  function drawCurve(currentCycle, p) {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const cssW = Math.max(260, Math.round(canvas.clientWidth || 440));
    const cssH = Math.max(130, Math.round(canvas.clientHeight || 150));
    if (canvas.width !== Math.round(cssW * dpr) || canvas.height !== Math.round(cssH * dpr)) {
      canvas.width = Math.round(cssW * dpr);
      canvas.height = Math.round(cssH * dpr);
    }

    ctx.save();
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const w = cssW;
    const h = cssH;
    ctx.clearRect(0, 0, w, h);

    const padL = 36;
    const padR = 14;
    const padT = 16;
    const padB = 24;
    const plotW = w - padL - padR;
    const plotH = h - padT - padB;

    const xOf = (c) => padL + (c / MAX_CYCLE) * plotW;
    const yOf = (frac) => padT + (1 - frac) * plotH;

    // Sweet-spot band around 120..180 bp
    ctx.fillStyle = "rgba(56, 189, 248, 0.09)";
    ctx.fillRect(xOf(120), padT, xOf(180) - xOf(120), plotH);

    // 50% noise threshold dashed line
    ctx.strokeStyle = "rgba(239, 68, 68, 0.45)";
    ctx.setLineDash([4, 4]);
    ctx.beginPath();
    ctx.moveTo(padL, yOf(0.5));
    ctx.lineTo(w - padR, yOf(0.5));
    ctx.stroke();
    ctx.setLineDash([]);

    // Axes
    ctx.strokeStyle = "#334155";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(padL, padT);
    ctx.lineTo(padL, h - padB);
    ctx.lineTo(w - padR, h - padB);
    ctx.stroke();

    // Axis labels
    ctx.fillStyle = "#94a3b8";
    ctx.font = "600 10px ui-monospace, monospace";
    ctx.fillText("100%", 4, yOf(1) + 4);
    ctx.fillText("50%", 10, yOf(0.5) + 4);
    ctx.fillText("0%", 16, yOf(0) + 4);
    [1, 50, 150, 250, 350].forEach((c) => {
      ctx.fillText(String(c), xOf(c) - 8, h - 7);
    });
    ctx.fillStyle = "#7dd3fc";
    ctx.fillText("150 bp sweet spot", xOf(122), padT + 11);

    // Exponential decay curve (1 - p)^N
    ctx.strokeStyle = "#22c55e";
    ctx.lineWidth = 2.2;
    ctx.beginPath();
    for (let c = 0; c <= MAX_CYCLE; c += 2) {
      const f = Math.pow(1 - p, c);
      const x = xOf(c);
      const y = yOf(f);
      if (c === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();

    // Current cycle marker
    const curFrac = Math.pow(1 - p, currentCycle);
    const cx = xOf(currentCycle);
    const cy = yOf(curFrac);

    ctx.strokeStyle = "rgba(255, 255, 255, 0.35)";
    ctx.beginPath();
    ctx.moveTo(cx, padT);
    ctx.lineTo(cx, h - padB);
    ctx.stroke();

    ctx.fillStyle = "#ffffff";
    ctx.beginPath();
    ctx.arc(cx, cy, 5, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = "#38bdf8";
    ctx.lineWidth = 2;
    ctx.stroke();
    ctx.restore();
  }

  function render() {
    const cInt = Math.round(cycle);
    cycleSlider.value = String(cInt);
    cycleValEl.textContent = "Cycle " + cInt;
    rateValEl.textContent = (rate * 100).toFixed(2) + "%";

    const syncExact = Math.pow(1 - rate, cInt);
    const noiseExact = 1 - syncExact;
    const lagExact = noiseExact * (2 / 3);
    const leadExact = noiseExact * (1 / 3);

    for (let i = 0; i < STRAND_COUNT; i++) {
      const ev = strandEvents[i];
      const cell = strandEls[i];
      const driftCount = cInt * rate;
      if (driftCount < ev.expWait1) {
        cell.className = "gd-singer gd-sync";
        cell.textContent = "A";
      } else if (driftCount < ev.expWait2) {
        cell.className = ev.dir < 0 ? "gd-singer gd-lag" : "gd-singer gd-lead";
        cell.textContent = ev.dir < 0 ? "T-1" : "C+1";
      } else {
        cell.className = ev.dir < 0 ? "gd-singer gd-lag" : "gd-singer gd-lead";
        cell.textContent = ev.dir < 0 ? "T-2" : "C+2";
      }
    }

    const syncPct = (syncExact * 100).toFixed(1);
    const lagPct = (lagExact * 100).toFixed(1);
    const leadPct = (leadExact * 100).toFixed(1);

    formulaEl.innerHTML =
      `<strong>Formula:</strong> <code>(${(1 - rate).toFixed(4)})<sup>${cInt}</sup> = ${syncPct}%</code> in sync`;
    mSync.style.width = syncPct + "%";
    mLag.style.width = lagPct + "%";
    mLead.style.width = leadPct + "%";
    breakdownEl.textContent = `${syncPct}% true A · ${lagPct}% lagged T · ${leadPct}% early C`;

    const r = Math.round(34 * syncExact + 239 * lagExact + 59 * leadExact);
    const g = Math.round(197 * syncExact + 68 * lagExact + 130 * leadExact);
    const b = Math.round(94 * syncExact + 68 * lagExact + 246 * leadExact);
    const glowPx = Math.round(syncExact * 18);
    pixelEl.style.backgroundColor = `rgb(${r}, ${g}, ${b})`;
    pixelEl.style.boxShadow = glowPx > 4 ? `0 0 ${glowPx}px rgba(${r}, ${g}, ${b}, 0.75)` : "none";

    if (syncExact >= 0.85) {
      pixelTitleEl.textContent = "Camera sees: Crisp Neon Green";
      pixelTitleEl.style.color = "#86efac";
      pixelDescEl.textContent = "Effortless base call: A (very high Phred quality).";
    } else if (syncExact >= 0.6) {
      pixelTitleEl.textContent = "Camera sees: Washed-Out Olive Green";
      pixelTitleEl.style.color = "#fde68a";
      pixelDescEl.textContent = "Over 1/4–1/3 of the choir has drifted. Still callable with phasing math, near the 150 bp sweet spot.";
    } else if (syncExact >= 0.45) {
      pixelTitleEl.textContent = "Camera sees: Murky Yellow-Gray";
      pixelTitleEl.style.color = "#fdba74";
      pixelDescEl.textContent = "Signal barely beats background noise — error rates spike steeply.";
    } else {
      pixelTitleEl.textContent = "Camera sees: Muddy Gray-Brown";
      pixelTitleEl.style.color = "#fca5a5";
      pixelDescEl.textContent = "Noise wins! Majority of strands are out of phase; reliable calling collapses.";
    }

    drawCurve(cInt, rate);
  }

  function stopLoop() {
    if (rafId !== null) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
    lastTs = 0;
  }

  function startLoop() {
    if (rafId !== null || !playing || !inView) return;
    lastTs = 0;
    rafId = requestAnimationFrame(animate);
  }

  function animate(ts) {
    rafId = null;
    if (!playing || !inView) {
      lastTs = 0;
      return;
    }
    if (!lastTs) lastTs = ts;
    const dt = Math.min(0.05, (ts - lastTs) / 1000);
    lastTs = ts;
    cycle += dt * 42;
    if (cycle >= MAX_CYCLE) {
      cycle = MAX_CYCLE;
      playing = false;
      playBtn.textContent = "Replay 1 \u2192 350";
      render();
      return;
    }
    render();
    rafId = requestAnimationFrame(animate);
  }

  cycleSlider.addEventListener("input", () => {
    playing = false;
    stopLoop();
    playBtn.textContent = "Play 1 \u2192 350";
    cycle = Number(cycleSlider.value);
    render();
  });

  rateSlider.addEventListener("input", () => {
    rate = Number(rateSlider.value) / 10000;
    render();
  });

  playBtn.addEventListener("click", () => {
    if (cycle >= MAX_CYCLE) cycle = 1;
    playing = !playing;
    playBtn.textContent = playing ? "Pause" : "Play 1 \u2192 350";
    if (playing) startLoop();
    else stopLoop();
  });

  resetBtn.addEventListener("click", () => {
    playing = false;
    stopLoop();
    playBtn.textContent = "Play 1 \u2192 350";
    cycle = 150;
    rate = 0.003;
    rateSlider.value = "30";
    render();
  });

  if (window.BlogInteractive && window.BlogInteractive.observeVisibility) {
    window.BlogInteractive.observeVisibility(mount, (vis) => {
      inView = vis;
      if (inView && playing) startLoop();
      else if (!inView) stopLoop();
    });
  }

  if ("ResizeObserver" in window) {
    new ResizeObserver(() => drawCurve(Math.round(cycle), rate)).observe(canvas);
  }

  render();
}
