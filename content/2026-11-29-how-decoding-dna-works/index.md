---
title: How Decoding DNA Actually Works (From Wet Spit to Digital Genome)
date: 2026-11-29
draft: true
description: Why DNA reads stop at 150 letters, why we read the genome 30× over, why FASTQ quality strings look like cartoon swear words, and how algorithms reassemble 600 million scraps — with live interactive simulations.
taxonomies:
  tags: [ biology, algorithms ]
extra:
  interactive: true
  styles: [ "widgets.css" ]
  scripts: [ "dna-anim.js" ]
---


<!-- more -->

{% <stage id="pipeline-map" title="Visual 0 — The Full Journey at a Glance (From Wet Spit to Digital Genome)" badge="End-to-End Map" wide={true} caption="Steps 1–3 happen physically inside test tubes and a glass flow cell; Steps 4–7 happen inside algorithms on a computer."> %}
<div class="gd-wrap">
  <svg class="gd-fc-svg" viewBox="0 0 760 225" role="img" aria-label="Six-step end-to-end DNA sequencing pipeline from saliva collection, shearing and bead sizing, flow-cell bridge cloning, 150-cycle laser imaging, FASTQ raw reads, to BWT alignment, pileup, and VCF output">
    <rect x="14" y="14" width="490" height="22" rx="6" fill="#0ea5e9" fill-opacity="0.16" stroke="#38bdf8" stroke-opacity="0.45"/>
    <text x="259" y="29" fill="#7dd3fc" font-size="11.5" font-weight="700" text-anchor="middle">PART I: WET LAB &amp; PHYSICS (Test Tubes &rarr; Glass Flow Cell)</text>
    <rect x="514" y="14" width="232" height="22" rx="6" fill="#a855f7" fill-opacity="0.18" stroke="#c084fc" stroke-opacity="0.45"/>
    <text x="630" y="29" fill="#e9d5ff" font-size="11.5" font-weight="700" text-anchor="middle">PART II: COMPUTER SCIENCE</text>
    <rect x="14" y="48" width="110" height="126" rx="9" fill="#0f172a" stroke="#38bdf8" stroke-width="1.5"/>
    <text x="69" y="68" fill="#7dd3fc" font-size="11" font-weight="800" text-anchor="middle">1. COLLECT</text>
    <text x="69" y="92" fill="#f8fafc" font-size="12" font-weight="700" text-anchor="middle">Spit / Blood</text>
    <text x="69" y="114" fill="#94a3b8" font-size="10.5" text-anchor="middle">Millions of cells</text>
    <text x="69" y="130" fill="#94a3b8" font-size="10.5" text-anchor="middle">= millions of</text>
    <text x="69" y="146" fill="#94a3b8" font-size="10.5" text-anchor="middle">identical books</text>
    <path d="M126 111 L138 111" stroke="#38bdf8" stroke-width="2.5"/><polygon points="140,111 133,107 133,115" fill="#38bdf8"/>
    <rect x="142" y="48" width="110" height="126" rx="9" fill="#0f172a" stroke="#22c55e" stroke-width="1.5"/>
    <text x="197" y="68" fill="#86efac" font-size="11" font-weight="800" text-anchor="middle">2. SHATTER</text>
    <text x="197" y="92" fill="#f8fafc" font-size="12" font-weight="700" text-anchor="middle">Bead Sieve</text>
    <text x="197" y="114" fill="#94a3b8" font-size="10.5" text-anchor="middle">Ultrasound cuts</text>
    <text x="197" y="130" fill="#94a3b8" font-size="10.5" text-anchor="middle">Filter 300–600 bp</text>
    <text x="197" y="146" fill="#94a3b8" font-size="10.5" text-anchor="middle">+ glue adapters</text>
    <path d="M254 111 L266 111" stroke="#38bdf8" stroke-width="2.5"/><polygon points="268,111 261,107 261,115" fill="#38bdf8"/>
    <rect x="270" y="48" width="110" height="126" rx="9" fill="#0f172a" stroke="#f59e0b" stroke-width="1.5"/>
    <text x="325" y="68" fill="#fde68a" font-size="11" font-weight="800" text-anchor="middle">3. CLONE</text>
    <text x="325" y="92" fill="#f8fafc" font-size="12" font-weight="700" text-anchor="middle">Flow Cell</text>
    <text x="325" y="114" fill="#94a3b8" font-size="10.5" text-anchor="middle">Anchor on glass</text>
    <text x="325" y="130" fill="#94a3b8" font-size="10.5" text-anchor="middle">Bridge copy into</text>
    <text x="325" y="146" fill="#94a3b8" font-size="10.5" text-anchor="middle">~1,000 twins/dot</text>
    <path d="M382 111 L394 111" stroke="#38bdf8" stroke-width="2.5"/><polygon points="396,111 389,107 389,115" fill="#38bdf8"/>
    <rect x="398" y="48" width="106" height="126" rx="9" fill="#0f172a" stroke="#ec4899" stroke-width="1.5"/>
    <text x="451" y="68" fill="#f9a8d4" font-size="11" font-weight="800" text-anchor="middle">4. PHOTO</text>
    <text x="451" y="92" fill="#f8fafc" font-size="12" font-weight="700" text-anchor="middle">150 Flashes</text>
    <text x="451" y="114" fill="#94a3b8" font-size="10.5" text-anchor="middle">Add 1 base &rarr; snap</text>
    <text x="451" y="130" fill="#94a3b8" font-size="10.5" text-anchor="middle">2&times;150 bp pairs</text>
    <text x="451" y="146" fill="#94a3b8" font-size="10.5" text-anchor="middle">30&times; depth</text>
    <path d="M506 111 L516 111" stroke="#c084fc" stroke-width="2.5"/><polygon points="518,111 511,107 511,115" fill="#c084fc"/>
    <rect x="520" y="48" width="106" height="126" rx="9" fill="#0f172a" stroke="#a855f7" stroke-width="1.5"/>
    <text x="573" y="68" fill="#e9d5ff" font-size="11" font-weight="800" text-anchor="middle">5. FASTQ</text>
    <text x="573" y="92" fill="#f8fafc" font-size="12" font-weight="700" text-anchor="middle">600M Reads</text>
    <text x="573" y="114" fill="#94a3b8" font-size="10.5" text-anchor="middle">~50–100 GB text</text>
    <text x="573" y="130" fill="#94a3b8" font-size="10.5" text-anchor="middle">Letters + Phred</text>
    <text x="573" y="146" fill="#94a3b8" font-size="10.5" text-anchor="middle">quality scores</text>
    <path d="M628 111 L638 111" stroke="#c084fc" stroke-width="2.5"/><polygon points="640,111 633,107 633,115" fill="#c084fc"/>
    <rect x="642" y="48" width="104" height="126" rx="9" fill="#0f172a" stroke="#4ade80" stroke-width="1.5"/>
    <text x="694" y="68" fill="#86efac" font-size="11" font-weight="800" text-anchor="middle">6. DECODE</text>
    <text x="694" y="92" fill="#f8fafc" font-size="12" font-weight="700" text-anchor="middle">BAM &rarr; VCF</text>
    <text x="694" y="114" fill="#94a3b8" font-size="10.5" text-anchor="middle">BWT + DP align</text>
    <text x="694" y="130" fill="#94a3b8" font-size="10.5" text-anchor="middle">Stack 30&times; pileup</text>
    <text x="694" y="146" fill="#94a3b8" font-size="10.5" text-anchor="middle">~4M unique diffs</text>
    <text x="380" y="204" fill="#94a3b8" font-size="12" text-anchor="middle">Notice the data funnel: 2 meters of DNA per cell &rarr; ~100 GB of raw flashing-dot reads &rarr; ~4 million personal variants (VCF).</text>
  </svg>
</div>
{% </stage> %}

## 当我们在读基因的时候我们在读什么

## 显微镜能派上用场吗

{% <stage title="Visual 1 — Two Physical Laws That Force Our Hand" badge="Physics & Mechanics" wide={true}> %}
<div class="gd-wrap">
  <p class="gd-sub">Why microscopes fail at the base-pair scale, and why DNA fragments must hit the 300–600 letter "Goldilocks" length.</p>
  <div class="gd-scale-box">
    <div class="gd-wave-row">
      <div class="gd-wave-label"><span>Visible Light Wavelength (~500 nm)</span><span>~1,470 DNA letters wide!</span></div>
      <div class="gd-wave-bar">Visible Light Wave (400–700 nm) — Completely Blind to Individual Letters</div>
    </div>
    <div class="gd-dna-track">
      <div class="gd-tiny-dot" title="0.34 nm"></div>
      <div style="font-size:12.5px;color:#cbd5e1"><strong style="color:#86efac">1 DNA letter spacing = 0.34 nm</strong> — smaller than 1 pixel compared to the light wave bar above. Even the best optical microscope blurs ~600 DNA letters into a single smudge.</div>
    </div>
    <div class="gd-bridge-grid">
      <div class="gd-bridge-card">
        <h4 style="color:#fca5a5">Too Short (&lt; 300 letters)</h4>
        <div class="gd-bridge-vis"><div class="gd-rod"></div></div>
        <div style="font-size:12px;color:#94a3b8">Floppy ssDNA actually clusters <em>too</em> fast (hijacking the chip), overlaps 2&times;150 reads, and causes <strong>adapter read-through</strong> below 150 bp (plus dsDNA arch stress at extreme shortness).</div>
      </div>
      <div class="gd-bridge-card">
        <h4 style="color:#86efac">Just Right (300–600 letters)</h4>
        <div class="gd-bridge-vis"><div class="gd-arch"></div></div>
        <div style="font-size:12px;color:#94a3b8">No read overlap, spans ~300 bp repeats, diffuses fast, and grows a tight, bright cluster of ~1,000 identical copies below the ~500–600 bp quality drop-off.</div>
      </div>
      <div class="gd-bridge-card">
        <h4 style="color:#fde68a">Too Long (&gt; 600–1,000 letters)</h4>
        <div class="gd-bridge-vis"><div class="gd-flop"></div></div>
        <div style="font-size:12px;color:#94a3b8">Diffuses slowly, loses its free end in 3D space (entropic looping penalty), crowds primers, and produces dimmer, fuzzier clusters with worse Read 2 quality.</div>
      </div>
    </div>
  </div>
</div>
{% </stage> %}

{% <stage id="bead-sieve" title="Visual 1A — How We Control Fragment Size (And Why Filtering Leaves Zero Holes)" badge="Wet-Lab Procedure" wide={true} caption="Click the 3 steps to see ultrasonic shearing, the 2-pass magnetic bead sieve, and why millions of cells guarantee 100% genome coverage."> %}
<div class="gd-wrap">
  <p class="gd-sub">How labs turn wildly random shattered DNA into a clean 300–600 bp library without losing a single gene.</p>
  <input type="radio" id="gd-sv-1" name="gd-sv" class="gd-radio">
  <input type="radio" id="gd-sv-2" name="gd-sv" class="gd-radio" checked>
  <input type="radio" id="gd-sv-3" name="gd-sv" class="gd-radio">
  <div class="gd-tabs">
    <label for="gd-sv-1" class="gd-tab">1. Ultrasonic Bell Curve</label>
    <label for="gd-sv-2" class="gd-tab">2. Magnetic Bead Sieve (2 Passes)</label>
    <label for="gd-sv-3" class="gd-tab">3. Millions of Cells (Zero Holes)</label>
  </div>
  <div class="gd-panel gd-sv1">
    <svg class="gd-fc-svg" viewBox="0 0 760 215" role="img" aria-label="Bell curve of DNA fragment lengths after ultrasonic shearing showing discarded short fragments below 300 bp, kept 300 to 600 bp peak around 450 bp, and discarded long fragments above 600 bp">
      <text x="380" y="26" fill="#e2e8f0" font-size="13" font-weight="700" text-anchor="middle">After Ultrasonic Shearing: Lengths Form a Bell Curve Centered Around ~450 bp</text>
      <rect x="80" y="44" width="160" height="122" fill="#ef4444" fill-opacity="0.1"/>
      <rect x="240" y="44" width="230" height="122" fill="#22c55e" fill-opacity="0.14"/>
      <rect x="470" y="44" width="210" height="122" fill="#f59e0b" fill-opacity="0.1"/>
      <path d="M80 166 C150 164, 210 130, 260 88 C300 54, 345 48, 355 48 C380 48, 425 68, 470 112 C530 156, 600 165, 680 166" fill="none" stroke="#38bdf8" stroke-width="3.5"/>
      <line x1="240" y1="44" x2="240" y2="166" stroke="#ef4444" stroke-width="1.5" stroke-dasharray="5 4"/>
      <line x1="470" y1="44" x2="470" y2="166" stroke="#f59e0b" stroke-width="1.5" stroke-dasharray="5 4"/>
      <line x1="355" y1="48" x2="355" y2="166" stroke="#4ade80" stroke-width="1.5" stroke-dasharray="3 3"/>
      <line x1="70" y1="166" x2="690" y2="166" stroke="#64748b" stroke-width="1.5"/>
      <text x="160" y="70" fill="#fca5a5" font-size="11.5" font-weight="700" text-anchor="middle">Discard (&lt; 300 bp)</text>
      <text x="355" y="74" fill="#86efac" font-size="12" font-weight="800" text-anchor="middle">KEEP (300–600 bp)</text>
      <text x="355" y="90" fill="#bbf7d0" font-size="10.5" text-anchor="middle">Mean ~450 bp (NOT exact!)</text>
      <text x="575" y="70" fill="#fde68a" font-size="11.5" font-weight="700" text-anchor="middle">Discard (&gt; 600 bp)</text>
      <text x="100" y="185" fill="#94a3b8" font-size="11" text-anchor="middle">100 bp</text>
      <text x="240" y="185" fill="#fca5a5" font-size="11.5" font-weight="700" text-anchor="middle">300 bp</text>
      <text x="355" y="185" fill="#86efac" font-size="11.5" font-weight="700" text-anchor="middle">~450 bp</text>
      <text x="470" y="185" fill="#fde68a" font-size="11.5" font-weight="700" text-anchor="middle">600 bp</text>
      <text x="650" y="185" fill="#94a3b8" font-size="11" text-anchor="middle">1,200+ bp</text>
    </svg>
    <div class="gd-note">Notice that “~450 bp” is the <strong>peak average</strong> of a bell curve — individual pieces inside the kept window still vary (370 bp, 442 bp, 530 bp).</div>
  </div>
  <div class="gd-panel gd-sv2">
    <svg class="gd-fc-svg" viewBox="0 0 760 220" role="img" aria-label="Two-pass SPRI magnetic bead size selection showing Pass 1 pulling out long >600 bp fragments on beads and keeping the liquid, and Pass 2 pulling 300 to 600 bp fragments onto beads while short <300 bp fragments wash away">
      <text x="380" y="24" fill="#bae6fd" font-size="13" font-weight="700" text-anchor="middle">Double-Sided Magnetic Bead Sieve (Longer DNA Sticks to Beads First!)</text>
      <rect x="24" y="42" width="332" height="162" rx="10" fill="#0f172a" stroke="#f59e0b" stroke-width="1.5"/>
      <text x="190" y="64" fill="#fde68a" font-size="12.5" font-weight="700" text-anchor="middle">Pass 1: Add LOW Bead Buffer</text>
      <rect x="64" y="78" width="70" height="106" rx="14" fill="#1e293b" stroke="#94a3b8" stroke-width="1.5"/>
      <rect x="136" y="106" width="22" height="52" rx="4" fill="#ef4444" stroke="#fca5a5"/>
      <text x="147" y="136" fill="#fff" font-size="10" font-weight="800" text-anchor="middle">MAG</text>
      <circle cx="122" cy="116" r="5" fill="#f59e0b"/><circle cx="122" cy="132" r="5" fill="#f59e0b"/><circle cx="122" cy="148" r="5" fill="#f59e0b"/>
      <circle cx="88" cy="110" r="3.5" fill="#4ade80"/><circle cx="96" cy="132" r="3.5" fill="#4ade80"/><circle cx="86" cy="152" r="3" fill="#fca5a5"/><circle cx="102" cy="158" r="3" fill="#fca5a5"/>
      <text x="255" y="102" fill="#fde68a" font-size="11.5" font-weight="700" text-anchor="middle">&gt;600 bp stick to magnet</text>
      <text x="255" y="118" fill="#fca5a5" font-size="11" text-anchor="middle">&rarr; Throw beads away!</text>
      <text x="255" y="148" fill="#86efac" font-size="11.5" font-weight="700" text-anchor="middle">Keep liquid (&lt;600 bp)</text>
      <text x="255" y="164" fill="#94a3b8" font-size="10.5" text-anchor="middle">Transfer to Tube 2 &rarr;</text>
      <path d="M362 124 L394 124" stroke="#38bdf8" stroke-width="3"/><polygon points="396,124 386,118 386,130" fill="#38bdf8"/>
      <rect x="402" y="42" width="334" height="162" rx="10" fill="#0f172a" stroke="#22c55e" stroke-width="1.5"/>
      <text x="569" y="64" fill="#86efac" font-size="12.5" font-weight="700" text-anchor="middle">Pass 2: Add MORE Bead Buffer</text>
      <rect x="442" y="78" width="70" height="106" rx="14" fill="#1e293b" stroke="#94a3b8" stroke-width="1.5"/>
      <rect x="514" y="106" width="22" height="52" rx="4" fill="#ef4444" stroke="#fca5a5"/>
      <text x="525" y="136" fill="#fff" font-size="10" font-weight="800" text-anchor="middle">MAG</text>
      <circle cx="500" cy="116" r="5" fill="#4ade80"/><circle cx="500" cy="132" r="5" fill="#4ade80"/><circle cx="500" cy="148" r="5" fill="#4ade80"/>
      <circle cx="466" cy="122" r="3" fill="#fca5a5"/><circle cx="476" cy="146" r="3" fill="#fca5a5"/><circle cx="464" cy="160" r="3" fill="#fca5a5"/>
      <text x="636" y="102" fill="#86efac" font-size="11.5" font-weight="700" text-anchor="middle">300–600 bp stick to magnet</text>
      <text x="636" y="118" fill="#bbf7d0" font-size="11" text-anchor="middle">&rarr; KEEP these beads!</text>
      <text x="636" y="148" fill="#fca5a5" font-size="11.5" font-weight="700" text-anchor="middle">&lt;300 bp stay in liquid</text>
      <text x="636" y="164" fill="#94a3b8" font-size="10.5" text-anchor="middle">&rarr; Pour down the drain!</text>
    </svg>
    <div class="gd-note">Finally, add pure water (no PEG) to Tube 2 — the <strong>300–600 bp</strong> pieces release cleanly off the beads, ready for the flow cell!</div>
  </div>
  <div class="gd-panel gd-sv3">
    <svg class="gd-fc-svg" viewBox="0 0 760 215" role="img" aria-label="Three identical copies of a chromosome from three different cells broken at different random positions so that even when one copy breaks a gene into a discarded short scrap, other cells preserve intact 430 bp and 490 bp fragments covering the entire gene">
      <text x="380" y="24" fill="#86efac" font-size="13" font-weight="700" text-anchor="middle">Why Throwing Away &lt;300 &amp; &gt;600 bp Scraps Leaves ZERO Holes: Millions of Identical Cells!</text>
      <rect x="290" y="38" width="180" height="148" rx="6" fill="#38bdf8" fill-opacity="0.1" stroke="#38bdf8" stroke-dasharray="4 3"/>
      <text x="380" y="54" fill="#7dd3fc" font-size="11" font-weight="700" text-anchor="middle">Target Gene Region</text>
      <text x="48" y="84" fill="#cbd5e1" font-size="11.5" font-weight="700">Cell #1:</text>
      <rect x="110" y="70" width="210" height="20" rx="4" fill="#22c55e" fill-opacity="0.4" stroke="#4ade80"/><text x="215" y="84" fill="#bbf7d0" font-size="10.5" text-anchor="middle">410 bp (kept)</text>
      <rect x="326" y="70" width="54" height="20" rx="4" fill="#ef4444" fill-opacity="0.35" stroke="#fca5a5" stroke-dasharray="3 2"/><text x="353" y="84" fill="#fca5a5" font-size="9.5" text-anchor="middle">90 bp &times;</text>
      <rect x="386" y="70" width="330" height="20" rx="4" fill="#f59e0b" fill-opacity="0.3" stroke="#fde68a" stroke-dasharray="3 2"/><text x="551" y="84" fill="#fde68a" font-size="10.5" text-anchor="middle">820 bp (discarded &times;)</text>
      <text x="48" y="124" fill="#cbd5e1" font-size="11.5" font-weight="700">Cell #2:</text>
      <rect x="110" y="110" width="130" height="20" rx="4" fill="#ef4444" fill-opacity="0.3" stroke="#fca5a5" stroke-dasharray="3 2"/><text x="175" y="124" fill="#fca5a5" font-size="10" text-anchor="middle">210 bp &times;</text>
      <rect x="246" y="110" width="230" height="20" rx="4" fill="#22c55e" fill-opacity="0.65" stroke="#4ade80" stroke-width="1.8"/><text x="361" y="124" fill="#fff" font-size="10.5" font-weight="700" text-anchor="middle">430 bp &mdash; KEPT! (covers gene)</text>
      <rect x="482" y="110" width="234" height="20" rx="4" fill="#22c55e" fill-opacity="0.4" stroke="#4ade80"/><text x="599" y="124" fill="#bbf7d0" font-size="10.5" text-anchor="middle">450 bp (kept)</text>
      <text x="48" y="164" fill="#cbd5e1" font-size="11.5" font-weight="700">Cell #3:</text>
      <rect x="110" y="150" width="205" height="20" rx="4" fill="#22c55e" fill-opacity="0.4" stroke="#4ade80"/><text x="212" y="164" fill="#bbf7d0" font-size="10.5" text-anchor="middle">400 bp (kept)</text>
      <rect x="321" y="150" width="255" height="20" rx="4" fill="#22c55e" fill-opacity="0.65" stroke="#4ade80" stroke-width="1.8"/><text x="448" y="164" fill="#fff" font-size="10.5" font-weight="700" text-anchor="middle">490 bp &mdash; KEPT! (overlapping)</text>
      <rect x="582" y="150" width="134" height="20" rx="4" fill="#ef4444" fill-opacity="0.3" stroke="#fca5a5" stroke-dasharray="3 2"/><text x="649" y="164" fill="#fca5a5" font-size="10" text-anchor="middle">190 bp &times;</text>
      <text x="380" y="202" fill="#94a3b8" font-size="11.5" text-anchor="middle">Multiply this by millions of cells in one saliva tube &rarr; every letter survives on thousands of overlapping 300–600 bp chunks.</text>
    </svg>
  </div>
</div>
{% </stage> %}

{{ <frame src="novaseq-6000-machine.jpg" alt="An Illumina NovaSeq 6000 DNA sequencing machine standing in a laboratory, with a touchscreen displaying live run graphs on top, a glowing green status strip, flow-cell loading tray, and large reagent cabinet underneath." caption="A real whole-genome sequencer (**Illumina NovaSeq 6000**): touchscreen + optics deck on top, chemical reagent drawers and waste jugs below. *(Photo: Magnus Manske, CC BY-SA 4.0, Wikimedia Commons)*" width={1200} height={1600} compact={true} tone="auto" /> }}

{{ <frame src="novaseq-6000-flow-cell.jpg" alt="Close-up photo of an Illumina NovaSeq 6000 S4 flow cell showing four horizontal dark glass microfluidic lanes inside a white plastic frame, diamond-shaped fluid inlet ports at each end, and rainbow iridescence across the glass." caption="The “glass slide” up close (**Illumina NovaSeq 6000 S4 flow cell**). Notice the **4 parallel hollow glass lanes**, the tiny diamond inlet/outlet ports at each end where liquid chemicals flow through, and that **rainbow CD-like shimmer** — caused by billions of microscopic nanowell pits etched directly into the glass. *(Photo: Ciro Santilli, CC BY-SA 4.0, Wikimedia Commons)*" width={1800} height={842} wide={true} tone="auto" /> }}

{% <stage id="flowcell-zoom" title="Visual 1B — Inside the “Glass Slide”: 4-Level Zoom (Machine &rarr; Glowing DNA)" badge="Click Zoom Level" wide={true} caption="How a fridge-sized sequencer, a palm-sized glass cartridge, nanoscale Velcro hooks, and glowing star-like DNA clusters fit together."> %}
<div class="gd-wrap">
  <p class="gd-sub">Step from <strong>1 meter</strong> down to <strong>100 nanometers</strong> to see what actually happens inside the flow cell.</p>
  <input type="radio" id="gd-fc-1" name="gd-fc" class="gd-radio">
  <input type="radio" id="gd-fc-2" name="gd-fc" class="gd-radio" checked>
  <input type="radio" id="gd-fc-3" name="gd-fc" class="gd-radio">
  <input type="radio" id="gd-fc-4" name="gd-fc" class="gd-radio">
  <div class="gd-tabs">
    <label for="gd-fc-1" class="gd-tab">1. Inside the Machine (~1 m)</label>
    <label for="gd-fc-2" class="gd-tab">2. Glass Sandwich (~15 cm)</label>
    <label for="gd-fc-3" class="gd-tab">3. Nanowell Floor (~100 nm)</label>
    <label for="gd-fc-4" class="gd-tab">4. Camera View (~1 &mu;m dots)</label>
  </div>
  <div class="gd-panel gd-fc1">
    <svg class="gd-fc-svg" viewBox="0 0 760 245" role="img" aria-label="Cutaway diagram of a DNA sequencer showing reagent pumps, flow cell stage, lasers, camera, and waste tank">
      <rect x="20" y="72" width="140" height="128" rx="10" fill="#1e293b" stroke="#475569" stroke-width="1.5"/>
      <text x="90" y="96" fill="#e2e8f0" font-size="13" font-weight="700" text-anchor="middle">Reagent Drawers</text>
      <rect x="38" y="108" width="28" height="46" rx="4" fill="#22c55e" fill-opacity="0.25" stroke="#22c55e"/>
      <rect x="76" y="108" width="28" height="46" rx="4" fill="#3b82f6" fill-opacity="0.25" stroke="#3b82f6"/>
      <rect x="114" y="108" width="28" height="46" rx="4" fill="#f59e0b" fill-opacity="0.25" stroke="#f59e0b"/>
      <text x="90" y="176" fill="#94a3b8" font-size="11" text-anchor="middle">DNA, enzymes, dyes,</text>
      <text x="90" y="190" fill="#94a3b8" font-size="11" text-anchor="middle">&amp; wash buffers</text>
      <path d="M160 136 L252 136" stroke="#38bdf8" stroke-width="4" stroke-dasharray="7 5"/>
      <polygon points="252,136 242,130 242,142" fill="#38bdf8"/>
      <text x="206" y="124" fill="#7dd3fc" font-size="11" font-weight="700" text-anchor="middle">Fluidic Pump</text>
      <rect x="305" y="16" width="150" height="58" rx="10" fill="#1e293b" stroke="#a855f7" stroke-width="1.5"/>
      <text x="380" y="40" fill="#e9d5ff" font-size="13" font-weight="700" text-anchor="middle">Lasers + Camera</text>
      <text x="380" y="58" fill="#94a3b8" font-size="11" text-anchor="middle">Scans glass tile by tile</text>
      <polygon points="355,74 405,74 438,124 322,124" fill="#a855f7" fill-opacity="0.16"/>
      <line x1="380" y1="74" x2="380" y2="124" stroke="#c084fc" stroke-width="2" stroke-dasharray="4 3"/>
      <rect x="255" y="124" width="250" height="28" rx="6" fill="#0ea5e9" fill-opacity="0.22" stroke="#38bdf8" stroke-width="2"/>
      <text x="380" y="142" fill="#f8fafc" font-size="12.5" font-weight="700" text-anchor="middle">FLOW CELL (“Glass Slide”)</text>
      <rect x="275" y="158" width="210" height="34" rx="8" fill="#1e293b" stroke="#475569" stroke-width="1.5"/>
      <text x="380" y="179" fill="#cbd5e1" font-size="11.5" text-anchor="middle">Heated / Cooled Metal Stage</text>
      <path d="M505 136 L598 136" stroke="#64748b" stroke-width="4" stroke-dasharray="7 5"/>
      <polygon points="598,136 588,130 588,142" fill="#64748b"/>
      <text x="551" y="124" fill="#94a3b8" font-size="11" text-anchor="middle">Used liquid</text>
      <rect x="602" y="96" width="136" height="96" rx="10" fill="#1e293b" stroke="#475569" stroke-width="1.5"/>
      <text x="670" y="136" fill="#cbd5e1" font-size="13" font-weight="700" text-anchor="middle">Waste Jug</text>
      <text x="670" y="156" fill="#94a3b8" font-size="11" text-anchor="middle">Collects spent wash</text>
      <text x="670" y="170" fill="#94a3b8" font-size="11" text-anchor="middle">&amp; leftover chemicals</text>
      <text x="380" y="226" fill="#94a3b8" font-size="12" text-anchor="middle">Think of the sequencer as a miniature automated chemistry lab + fluorescent camera built around one flat glass chip.</text>
    </svg>
    <div class="gd-fc-meta"><span class="gd-fc-pill">Fluidics: pumps 4 steps/cycle</span><span class="gd-fc-pill">Optics: lasers + CMOS camera</span><span class="gd-fc-pill">Runs ~24–44 hours per flow cell</span></div>
  </div>
  <div class="gd-panel gd-fc2">
    <svg class="gd-fc-svg" viewBox="0 0 760 245" role="img" aria-label="Side cross-section of a flow cell showing top glass plate, hollow liquid tunnel, and bottom glass plate coated with DNA anchors">
      <text x="380" y="26" fill="#bae6fd" font-size="13" font-weight="700" text-anchor="middle">Side Cutaway of ONE Hollow Glass Lane (Why It’s Called a “Flow” Cell)</text>
      <rect x="65" y="48" width="630" height="30" rx="5" fill="#94a3b8" fill-opacity="0.22" stroke="#cbd5e1" stroke-width="1.5"/>
      <text x="380" y="67" fill="#e2e8f0" font-size="12" font-weight="700" text-anchor="middle">Top Glass Plate (optically clear — laser &amp; camera look straight through here)</text>
      <rect x="65" y="78" width="630" height="68" fill="#0ea5e9" fill-opacity="0.14"/>
      <line x1="65" y1="78" x2="65" y2="146" stroke="#38bdf8" stroke-dasharray="4 4"/>
      <line x1="695" y1="78" x2="695" y2="146" stroke="#38bdf8" stroke-dasharray="4 4"/>
      <path d="M25 112 L145 112" stroke="#38bdf8" stroke-width="3.5"/>
      <polygon points="145,112 135,106 135,118" fill="#38bdf8"/>
      <path d="M235 112 L345 112" stroke="#38bdf8" stroke-width="3" stroke-opacity="0.8"/>
      <polygon points="345,112 335,106 335,118" fill="#38bdf8"/>
      <path d="M435 112 L545 112" stroke="#38bdf8" stroke-width="3" stroke-opacity="0.8"/>
      <polygon points="545,112 535,106 535,118" fill="#38bdf8"/>
      <path d="M625 112 L735 112" stroke="#38bdf8" stroke-width="3.5"/>
      <polygon points="735,112 725,106 725,118" fill="#38bdf8"/>
      <text x="52" y="102" fill="#7dd3fc" font-size="11" font-weight="700" text-anchor="middle">INLET</text>
      <text x="712" y="102" fill="#7dd3fc" font-size="11" font-weight="700" text-anchor="middle">OUTLET</text>
      <text x="380" y="99" fill="#bae6fd" font-size="12" font-weight="700" text-anchor="middle">Hollow Microfluidic Tunnel (~0.1 mm tall — thickness of a human hair)</text>
      <text x="380" y="132" fill="#94a3b8" font-size="11.5" text-anchor="middle">Liquid DNA scraps, enzymes, fluorescent letters &amp; wash solutions flow through here</text>
      <rect x="65" y="146" width="630" height="36" rx="5" fill="#334155" fill-opacity="0.65" stroke="#cbd5e1" stroke-width="1.5"/>
      <path d="M120 146 L120 137 M135 146 L135 137 M150 146 L150 137 M165 146 L165 137 M260 146 L260 137 M275 146 L275 137 M290 146 L290 137 M305 146 L305 137 M450 146 L450 137 M465 146 L465 137 M480 146 L480 137 M495 146 L495 137 M590 146 L590 137 M605 146 L605 137 M620 146 L620 137" stroke="#4ade80" stroke-width="2"/>
      <text x="380" y="169" fill="#e2e8f0" font-size="12" font-weight="700" text-anchor="middle">Bottom Glass Plate — coated with billions of microscopic DNA anchor hooks</text>
      <text x="380" y="212" fill="#94a3b8" font-size="12" text-anchor="middle">Nothing sits exposed in the open air: your DNA is chemically anchored to the glass floor inside a sealed channel.</text>
    </svg>
    <div class="gd-fc-meta"><span class="gd-fc-pill">NovaSeq S4 has 4 separate lanes</span><span class="gd-fc-pill">Channel height: ~0.1 mm</span><span class="gd-fc-pill">DNA stays glued while liquids wash past</span></div>
  </div>
  <div class="gd-panel gd-fc3">
    <svg class="gd-fc-svg" viewBox="0 0 760 245" role="img" aria-label="Nanoscale view of etched nanowells on the glass floor carpeted with short P5 and P7 DNA primer hooks catching a DNA fragment">
      <text x="380" y="24" fill="#86efac" font-size="13" font-weight="700" text-anchor="middle">Zooming 100,000&times; Into the Glass Floor: Etched Nanowells + “DNA Velcro” Lawn</text>
      <path d="M20 165 L120 165 L135 202 L295 202 L310 165 L450 165 L465 202 L625 202 L640 165 L740 165 L740 226 L20 226 Z" fill="#1e293b" stroke="#64748b" stroke-width="1.8"/>
      <text x="215" y="220" fill="#94a3b8" font-size="11.5" font-weight="700" text-anchor="middle">Nanowell #1 (~300–400 nm wide)</text>
      <text x="545" y="220" fill="#94a3b8" font-size="11.5" font-weight="700" text-anchor="middle">Nanowell #2 (holds a different DNA scrap)</text>
      <line x1="158" y1="202" x2="158" y2="178" stroke="#38bdf8" stroke-width="3"/>
      <line x1="184" y1="202" x2="184" y2="178" stroke="#f59e0b" stroke-width="3"/>
      <line x1="215" y1="202" x2="215" y2="178" stroke="#38bdf8" stroke-width="3"/>
      <line x1="246" y1="202" x2="246" y2="178" stroke="#f59e0b" stroke-width="3"/>
      <line x1="272" y1="202" x2="272" y2="178" stroke="#38bdf8" stroke-width="3"/>
      <path d="M158 178 C158 88, 246 88, 246 178" fill="none" stroke="#4ade80" stroke-width="3.5"/>
      <circle cx="158" cy="178" r="4" fill="#38bdf8"/>
      <circle cx="246" cy="178" r="4" fill="#f59e0b"/>
      <text x="202" y="88" fill="#86efac" font-size="11.5" font-weight="700" text-anchor="middle">1 DNA scrap arching over</text>
      <text x="202" y="102" fill="#94a3b8" font-size="10.5" text-anchor="middle">(Bridge Amplification)</text>
      <line x1="485" y1="202" x2="485" y2="146" stroke="#c084fc" stroke-width="2.5"/>
      <line x1="498" y1="202" x2="498" y2="142" stroke="#c084fc" stroke-width="2.5"/>
      <line x1="511" y1="202" x2="511" y2="148" stroke="#c084fc" stroke-width="2.5"/>
      <line x1="524" y1="202" x2="524" y2="140" stroke="#c084fc" stroke-width="2.5"/>
      <line x1="537" y1="202" x2="537" y2="145" stroke="#c084fc" stroke-width="2.5"/>
      <line x1="550" y1="202" x2="550" y2="141" stroke="#c084fc" stroke-width="2.5"/>
      <line x1="563" y1="202" x2="563" y2="147" stroke="#c084fc" stroke-width="2.5"/>
      <line x1="576" y1="202" x2="576" y2="143" stroke="#c084fc" stroke-width="2.5"/>
      <line x1="589" y1="202" x2="589" y2="148" stroke="#c084fc" stroke-width="2.5"/>
      <line x1="602" y1="202" x2="602" y2="144" stroke="#c084fc" stroke-width="2.5"/>
      <text x="545" y="114" fill="#e9d5ff" font-size="11.5" font-weight="700" text-anchor="middle">After ~35 copy rounds:</text>
      <text x="545" y="129" fill="#cbd5e1" font-size="10.5" text-anchor="middle">1 full Cluster (~1,000 identical twins!)</text>
      <rect x="20" y="38" width="215" height="32" rx="6" fill="#0f172a" stroke="#334155"/>
      <line x1="34" y1="54" x2="50" y2="54" stroke="#38bdf8" stroke-width="3"/>
      <text x="56" y="58" fill="#cbd5e1" font-size="11">P5 hook</text>
      <line x1="120" y1="54" x2="136" y2="54" stroke="#f59e0b" stroke-width="3"/>
      <text x="142" y="58" fill="#cbd5e1" font-size="11">P7 hook</text>
    </svg>
    <div class="gd-fc-meta"><span class="gd-fc-pill">Billions of etched pits = rainbow shimmer</span><span class="gd-fc-pill">Hooks match adapters glued to your DNA</span><span class="gd-fc-pill">1 nanowell = 1 pure clonal cluster</span></div>
  </div>
  <div class="gd-panel gd-fc4">
    <svg class="gd-fc-svg" viewBox="0 0 760 245" role="img" aria-label="Simulated fluorescence camera image of a flow cell showing a dark background with dozens of glowing green, red, blue, and yellow cluster dots">
      <rect x="18" y="20" width="420" height="205" rx="9" fill="#000000" stroke="#334155" stroke-width="1.5"/>
      <circle cx="62" cy="58" r="6" fill="#22c55e"/><circle cx="112" cy="58" r="6" fill="#ef4444"/><circle cx="162" cy="58" r="6" fill="#3b82f6"/><circle cx="212" cy="58" r="6" fill="#f59e0b"/><circle cx="262" cy="58" r="6" fill="#22c55e"/><circle cx="312" cy="58" r="6" fill="#3b82f6"/><circle cx="362" cy="58" r="6" fill="#ef4444"/><circle cx="404" cy="58" r="5" fill="#1e293b"/>
      <circle cx="87" cy="96" r="6" fill="#3b82f6"/><circle cx="137" cy="96" r="6" fill="#22c55e"/><circle cx="187" cy="96" r="6" fill="#f59e0b"/><circle cx="237" cy="96" r="6" fill="#ef4444"/><circle cx="287" cy="96" r="6" fill="#22c55e"/><circle cx="337" cy="96" r="6" fill="#f59e0b"/><circle cx="387" cy="96" r="6" fill="#3b82f6"/>
      <circle cx="62" cy="134" r="6" fill="#f59e0b"/><circle cx="112" cy="134" r="6" fill="#3b82f6"/><circle cx="162" cy="134" r="6" fill="#22c55e"/><circle cx="212" cy="134" r="7" fill="#22c55e" stroke="#ffffff" stroke-width="2"/><circle cx="262" cy="134" r="6" fill="#ef4444"/><circle cx="312" cy="134" r="6" fill="#f59e0b"/><circle cx="362" cy="134" r="6" fill="#22c55e"/><circle cx="404" cy="134" r="6" fill="#ef4444"/>
      <circle cx="87" cy="172" r="6" fill="#ef4444"/><circle cx="137" cy="172" r="6" fill="#f59e0b"/><circle cx="187" cy="172" r="6" fill="#3b82f6"/><circle cx="237" cy="172" r="6" fill="#3b82f6"/><circle cx="287" cy="172" r="6" fill="#ef4444"/><circle cx="337" cy="172" r="6" fill="#22c55e"/><circle cx="387" cy="172" r="6" fill="#f59e0b"/>
      <circle cx="62" cy="204" r="5" fill="#1e293b"/><circle cx="112" cy="204" r="6" fill="#22c55e"/><circle cx="162" cy="204" r="6" fill="#ef4444"/><circle cx="212" cy="204" r="6" fill="#f59e0b"/><circle cx="262" cy="204" r="6" fill="#3b82f6"/><circle cx="312" cy="204" r="6" fill="#22c55e"/><circle cx="362" cy="204" r="6" fill="#3b82f6"/><circle cx="404" cy="204" r="6" fill="#22c55e"/>
      <line x1="221" y1="134" x2="462" y2="96" stroke="#ffffff" stroke-width="1.5" stroke-dasharray="4 3"/>
      <rect x="462" y="28" width="278" height="186" rx="10" fill="#0f172a" stroke="#334155" stroke-width="1.5"/>
      <text x="480" y="54" fill="#f8fafc" font-size="13.5" font-weight="700">What the Camera Actually Sees</text>
      <text x="480" y="78" fill="#cbd5e1" font-size="12">The sequencer NEVER “sees” a double helix.</text>
      <text x="480" y="98" fill="#cbd5e1" font-size="12">It photographs a starry grid of glowing dots:</text>
      <text x="480" y="126" fill="#86efac" font-size="12" font-weight="700">&bull; Highlighted dot = 1 Cluster (~1,000 copies)</text>
      <text x="480" y="146" fill="#94a3b8" font-size="11.5">This cycle it flashed Green &rarr; letter is A.</text>
      <text x="480" y="172" fill="#94a3b8" font-size="11.5">Next cycle, the camera snaps the same</text>
      <text x="480" y="188" fill="#94a3b8" font-size="11.5">X/Y dot again &mdash; 150 photos in a row!</text>
      <text x="480" y="206" fill="#64748b" font-size="11">(Dark dots = empty nanowells)</text>
    </svg>
    <div class="gd-fc-meta"><span class="gd-fc-pill">Up to ~10 billion clusters per S4 flow cell</span><span class="gd-fc-pill">Each X/Y dot &rarr; 1 read in your FASTQ file</span></div>
  </div>
</div>
{% </stage> %}

{% <stage id="bridge-amp" title="Visual 1C — Bridge Amplification: How 1 DNA Scrap Physically Becomes ~1,000 Twins" badge="5-Step Mechanism" wide={true} caption="Thermal jiggling bends each floppy single strand into a bridge so polymerase can double it right on the glass floor (1 → 2 → 4 → ... → ~1,000)."> %}
<div class="gd-wrap">
  <p class="gd-sub">Step through how a single floating DNA fragment turns into a tight clonal lawn of ~1,000 identical copies inside one nanowell.</p>
  <input type="radio" id="gd-ba-1" name="gd-ba" class="gd-radio">
  <input type="radio" id="gd-ba-2" name="gd-ba" class="gd-radio">
  <input type="radio" id="gd-ba-3" name="gd-ba" class="gd-radio" checked>
  <input type="radio" id="gd-ba-4" name="gd-ba" class="gd-radio">
  <input type="radio" id="gd-ba-5" name="gd-ba" class="gd-radio">
  <div class="gd-tabs">
    <label for="gd-ba-1" class="gd-tab">1. Catch (1 copy)</label>
    <label for="gd-ba-2" class="gd-tab">2. Weld to Glass</label>
    <label for="gd-ba-3" class="gd-tab">3. Bend (Bridge)</label>
    <label for="gd-ba-4" class="gd-tab">4. Copy &amp; Unzip (1 &rarr; 2)</label>
    <label for="gd-ba-5" class="gd-tab">5. Repeat ~30&times; (&rarr; ~1,000)</label>
  </div>
  <div class="gd-panel gd-ba1">
    <svg class="gd-fc-svg" viewBox="0 0 760 210" role="img" aria-label="Step 1: One single-stranded DNA fragment with P5 and P7 adapters catches onto a matching blue P5 hook on the glass floor">
      <rect x="20" y="168" width="720" height="28" rx="4" fill="#1e293b" stroke="#64748b"/>
      <text x="380" y="187" fill="#94a3b8" font-size="11.5" font-weight="700" text-anchor="middle">Glass Flow-Cell Floor (dense carpet of P5 Blue &amp; P7 Orange Velcro hooks)</text>
      <line x1="120" y1="168" x2="120" y2="142" stroke="#38bdf8" stroke-width="3.5"/>
      <line x1="210" y1="168" x2="210" y2="142" stroke="#f59e0b" stroke-width="3.5"/>
      <line x1="300" y1="168" x2="300" y2="142" stroke="#38bdf8" stroke-width="3.5"/>
      <line x1="390" y1="168" x2="390" y2="142" stroke="#f59e0b" stroke-width="3.5"/>
      <line x1="480" y1="168" x2="480" y2="142" stroke="#38bdf8" stroke-width="3.5"/>
      <line x1="570" y1="168" x2="570" y2="142" stroke="#f59e0b" stroke-width="3.5"/>
      <line x1="650" y1="168" x2="650" y2="142" stroke="#38bdf8" stroke-width="3.5"/>
      <path d="M308 148 L308 66" stroke="#22c55e" stroke-width="4" stroke-linecap="round"/>
      <line x1="308" y1="148" x2="308" y2="132" stroke="#38bdf8" stroke-width="4.5"/>
      <line x1="308" y1="78" x2="308" y2="62" stroke="#f59e0b" stroke-width="4.5"/>
      <text x="330" y="74" fill="#fde68a" font-size="11.5" font-weight="700">&larr; Orange P7 handle (free tip)</text>
      <text x="330" y="108" fill="#86efac" font-size="12" font-weight="700">1 floating DNA scrap</text>
      <text x="330" y="138" fill="#7dd3fc" font-size="11.5" font-weight="700">&larr; Blue P5 end snaps onto Blue hook!</text>
      <text x="380" y="30" fill="#e2e8f0" font-size="13" font-weight="700" text-anchor="middle">Step 1: A floating single-stranded DNA scrap hooks onto a matching Blue P5 anchor</text>
    </svg>
    <div class="gd-note">Like a piece of kelp snagging onto the ocean floor, one DNA fragment is now tethered to a specific spot on the glass.</div>
  </div>
  <div class="gd-panel gd-ba2">
    <svg class="gd-fc-svg" viewBox="0 0 760 210" role="img" aria-label="Step 2: Polymerase copies the template starting from the glass hook, permanently welding the new strand to the glass while the original washes away">
      <rect x="20" y="168" width="720" height="28" rx="4" fill="#1e293b" stroke="#64748b"/>
      <text x="380" y="187" fill="#94a3b8" font-size="11.5" font-weight="700" text-anchor="middle">Glass Flow-Cell Floor</text>
      <line x1="120" y1="168" x2="120" y2="142" stroke="#38bdf8" stroke-width="3.5"/>
      <line x1="210" y1="168" x2="210" y2="142" stroke="#f59e0b" stroke-width="3.5"/>
      <line x1="300" y1="168" x2="300" y2="62" stroke="#4ade80" stroke-width="4"/>
      <line x1="300" y1="168" x2="300" y2="142" stroke="#38bdf8" stroke-width="4.5"/>
      <line x1="300" y1="78" x2="300" y2="62" stroke="#f59e0b" stroke-width="4.5"/>
      <circle cx="300" cy="168" r="5" fill="#38bdf8" stroke="#ffffff" stroke-width="1.5"/>
      <path d="M322 140 L344 74" stroke="#64748b" stroke-width="3" stroke-dasharray="5 4"/>
      <text x="355" y="92" fill="#94a3b8" font-size="11.5">Original floating strand melts off &amp; washes away</text>
      <text x="155" y="106" fill="#86efac" font-size="12" font-weight="700" text-anchor="middle">New copy is chemically</text>
      <text x="155" y="122" fill="#86efac" font-size="12" font-weight="700" text-anchor="middle">WELDED to the glass &rarr;</text>
      <line x1="390" y1="168" x2="390" y2="142" stroke="#f59e0b" stroke-width="3.5"/>
      <line x1="480" y1="168" x2="480" y2="142" stroke="#38bdf8" stroke-width="3.5"/>
      <line x1="570" y1="168" x2="570" y2="142" stroke="#f59e0b" stroke-width="3.5"/>
      <line x1="650" y1="168" x2="650" y2="142" stroke="#38bdf8" stroke-width="3.5"/>
      <text x="380" y="30" fill="#e2e8f0" font-size="13" font-weight="700" text-anchor="middle">Step 2: Polymerase extends the glass hook into a permanently anchored DNA strand</text>
    </svg>
    <div class="gd-note">Because DNA polymerase grows directly out of the glass-glued hook, the newly built strand cannot wash away during future chemical rinses.</div>
  </div>
  <div class="gd-panel gd-ba3">
    <svg class="gd-fc-svg" viewBox="0 0 760 210" role="img" aria-label="Step 3: The floppy single-stranded DNA bends over like a bridge so its free orange P7 tip touches an adjacent orange hook on the glass">
      <rect x="20" y="168" width="720" height="28" rx="4" fill="#1e293b" stroke="#64748b"/>
      <text x="380" y="187" fill="#94a3b8" font-size="11.5" font-weight="700" text-anchor="middle">Glass Flow-Cell Floor</text>
      <line x1="120" y1="168" x2="120" y2="142" stroke="#38bdf8" stroke-width="3.5"/>
      <line x1="210" y1="168" x2="210" y2="142" stroke="#f59e0b" stroke-width="3.5"/>
      <line x1="300" y1="168" x2="300" y2="142" stroke="#38bdf8" stroke-width="4.5"/>
      <line x1="430" y1="168" x2="430" y2="142" stroke="#f59e0b" stroke-width="4.5"/>
      <path d="M300 142 C300 58, 430 58, 430 142" fill="none" stroke="#4ade80" stroke-width="4"/>
      <circle cx="300" cy="142" r="5" fill="#38bdf8"/>
      <circle cx="430" cy="142" r="5" fill="#f59e0b"/>
      <text x="365" y="64" fill="#86efac" font-size="12.5" font-weight="700" text-anchor="middle">Floppy ssDNA bends over into a BRIDGE!</text>
      <text x="530" y="138" fill="#fde68a" font-size="11.5" font-weight="700">&larr; Orange tip snaps onto</text>
      <text x="530" y="153" fill="#fde68a" font-size="11.5">neighboring Orange P7 hook</text>
      <line x1="560" y1="168" x2="560" y2="142" stroke="#38bdf8" stroke-width="3.5"/>
      <line x1="650" y1="168" x2="650" y2="142" stroke="#f59e0b" stroke-width="3.5"/>
      <text x="380" y="30" fill="#e2e8f0" font-size="13" font-weight="700" text-anchor="middle">Step 3: Thermal jiggling bends the strand over to touch a neighboring Orange P7 hook</text>
    </svg>
    <div class="gd-note">Single-stranded DNA is super flexible (~1–3 nm persistence length), so its free tip naturally arches down and latches onto a nearby complementary hook.</div>
  </div>
  <div class="gd-panel gd-ba4">
    <svg class="gd-fc-svg" viewBox="0 0 760 210" role="img" aria-label="Step 4: Polymerase copies the arched bridge into double-stranded DNA, then a chemical wash unzips the two rails so two upright strands stand side by side">
      <rect x="20" y="168" width="720" height="28" rx="4" fill="#1e293b" stroke="#64748b"/>
      <text x="380" y="187" fill="#94a3b8" font-size="11.5" font-weight="700" text-anchor="middle">Glass Flow-Cell Floor</text>
      <line x1="120" y1="168" x2="120" y2="142" stroke="#38bdf8" stroke-width="4"/>
      <line x1="250" y1="168" x2="250" y2="142" stroke="#f59e0b" stroke-width="4"/>
      <path d="M120 142 C120 62, 250 62, 250 142" fill="none" stroke="#4ade80" stroke-width="3.5"/>
      <path d="M128 142 C128 72, 242 72, 242 142" fill="none" stroke="#c084fc" stroke-width="3.5"/>
      <text x="185" y="64" fill="#e9d5ff" font-size="11.5" font-weight="700" text-anchor="middle">Copy arch (double-stranded)</text>
      <path d="M300 116 L390 116" stroke="#38bdf8" stroke-width="3"/>
      <polygon points="390,116 378,110 378,122" fill="#38bdf8"/>
      <text x="345" y="104" fill="#7dd3fc" font-size="11.5" font-weight="700" text-anchor="middle">Unzip (Denature)</text>
      <line x1="470" y1="168" x2="470" y2="66" stroke="#4ade80" stroke-width="4"/>
      <line x1="470" y1="168" x2="470" y2="142" stroke="#38bdf8" stroke-width="4.5"/>
      <line x1="560" y1="168" x2="560" y2="66" stroke="#c084fc" stroke-width="4"/>
      <line x1="560" y1="168" x2="560" y2="142" stroke="#f59e0b" stroke-width="4.5"/>
      <text x="515" y="54" fill="#86efac" font-size="12.5" font-weight="700" text-anchor="middle">1 strand just became 2!</text>
      <text x="652" y="116" fill="#94a3b8" font-size="11.5" text-anchor="middle">Both spring upright,</text>
      <text x="652" y="132" fill="#94a3b8" font-size="11.5" text-anchor="middle">ready to bend again!</text>
      <text x="380" y="30" fill="#e2e8f0" font-size="13" font-weight="700" text-anchor="middle">Step 4: Polymerase builds the partner rail, then a wash unzips them into 2 upright strands</text>
    </svg>
    <div class="gd-note">Notice that both strands are welded right next to each other — one forward copy (on Blue) and one reverse-complement copy (on Orange).</div>
  </div>
  <div class="gd-panel gd-ba5">
    <svg class="gd-fc-svg" viewBox="0 0 760 210" role="img" aria-label="Step 5: After about 30 rounds of doubling, ~1,000 identical DNA strands crowd one nanowell, then reverse strands are cleaved off so all remaining copies read the same direction">
      <rect x="20" y="168" width="720" height="28" rx="4" fill="#1e293b" stroke="#64748b"/>
      <text x="380" y="187" fill="#94a3b8" font-size="11.5" font-weight="700" text-anchor="middle">1 Single Nanowell / Cluster Spot (~0.5 &mu;m wide)</text>
      <line x1="80" y1="168" x2="80" y2="82" stroke="#4ade80" stroke-width="3"/><line x1="96" y1="168" x2="96" y2="86" stroke="#c084fc" stroke-width="3"/><line x1="112" y1="168" x2="112" y2="80" stroke="#4ade80" stroke-width="3"/><line x1="128" y1="168" x2="128" y2="84" stroke="#c084fc" stroke-width="3"/><line x1="144" y1="168" x2="144" y2="79" stroke="#4ade80" stroke-width="3"/><line x1="160" y1="168" x2="160" y2="85" stroke="#c084fc" stroke-width="3"/><line x1="176" y1="168" x2="176" y2="82" stroke="#4ade80" stroke-width="3"/><line x1="192" y1="168" x2="192" y2="86" stroke="#c084fc" stroke-width="3"/><line x1="208" y1="168" x2="208" y2="80" stroke="#4ade80" stroke-width="3"/><line x1="224" y1="168" x2="224" y2="84" stroke="#c084fc" stroke-width="3"/><line x1="240" y1="168" x2="240" y2="81" stroke="#4ade80" stroke-width="3"/><line x1="256" y1="168" x2="256" y2="85" stroke="#c084fc" stroke-width="3"/>
      <text x="168" y="64" fill="#cbd5e1" font-size="11.5" font-weight="700" text-anchor="middle">2 &rarr; 4 &rarr; 8 &rarr; ... &rarr; ~1,000 mixed strands</text>
      <path d="M292 120 L402 120" stroke="#f59e0b" stroke-width="3"/>
      <polygon points="402,120 390,114 390,126" fill="#f59e0b"/>
      <text x="347" y="106" fill="#fde68a" font-size="11.5" font-weight="700" text-anchor="middle">Final “Haircut”</text>
      <text x="347" y="138" fill="#94a3b8" font-size="10.5" text-anchor="middle">Snip &amp; wash reverse copies</text>
      <line x1="448" y1="168" x2="448" y2="80" stroke="#4ade80" stroke-width="3.5"/><line x1="472" y1="168" x2="472" y2="83" stroke="#4ade80" stroke-width="3.5"/><line x1="496" y1="168" x2="496" y2="79" stroke="#4ade80" stroke-width="3.5"/><line x1="520" y1="168" x2="520" y2="82" stroke="#4ade80" stroke-width="3.5"/><line x1="544" y1="168" x2="544" y2="80" stroke="#4ade80" stroke-width="3.5"/><line x1="568" y1="168" x2="568" y2="84" stroke="#4ade80" stroke-width="3.5"/><line x1="592" y1="168" x2="592" y2="79" stroke="#4ade80" stroke-width="3.5"/><line x1="616" y1="168" x2="616" y2="83" stroke="#4ade80" stroke-width="3.5"/><line x1="640" y1="168" x2="640" y2="81" stroke="#4ade80" stroke-width="3.5"/><line x1="664" y1="168" x2="664" y2="82" stroke="#4ade80" stroke-width="3.5"/>
      <text x="556" y="64" fill="#86efac" font-size="12" font-weight="700" text-anchor="middle">All ~1,000 copies point the SAME way!</text>
      <text x="380" y="30" fill="#e2e8f0" font-size="13" font-weight="700" text-anchor="middle">Step 5: Exponential doubling fills the spot, then one quick snip aligns the whole choir</text>
    </svg>
    <div class="gd-note">In theory 10 perfect doublings give <code>2<sup>10</sup> = 1,024</code>; in practice ~25–35 imperfect rounds fill every free hook in the spot. Snipping off the reverse strands ensures all ~1,000 remaining strands flash the exact same letter together on Cycle 1!</div>
  </div>
</div>
{% </stage> %}

{{ <anim src="sbs-sim.html" title="Interactive 2 — Sequencing-by-Synthesis (SBS) Live Flow-Cell Simulator" badge="Live Animation" height={430} wide={true} caption="Type any A/T/C/G template sequence, adjust speed, or step cycle by cycle to watch Flow → Wash → Laser Flash → Snip in real time." /> }}

{% <stage id="dephasing-sim" title="Interactive 3 — Why 150? Live Dephasing Choir & Signal Decay Simulator" badge="Live Simulator" wide={true} caption="Press Play or scrub the cycle slider (1 → 350) and error rate to watch 40 strands fall out of phase and blur the camera pixel."> %}
<div class="gd-wrap" id="gd-dephasing-app">
  <p class="gd-sub">Suppose the true letter for this cycle is <strong style="color:#22c55e">Green (A)</strong>, the previous letter was <strong style="color:#ef4444">Red (T)</strong>, and the next letter is <strong style="color:#3b82f6">Blue (C)</strong>. Adjust the cycle count and per-cycle error rate below.</p>
  <div class="gd-ctrl-bar">
    <button type="button" class="gd-btn" data-play>Play 1 &rarr; 350</button>
    <button type="button" class="gd-btn gd-btn-ghost" data-reset>Reset (150)</button>
    <label class="gd-slider-group">
      <span>Cycle:</span>
      <input type="range" min="1" max="350" value="150" data-cycle-slider aria-label="Sequencing cycle number">
      <span class="gd-slider-val" data-cycle-val>Cycle 150</span>
    </label>
    <label class="gd-slider-group">
      <span>Error/cycle:</span>
      <input type="range" min="10" max="60" value="30" data-rate-slider aria-label="Per-cycle dephasing error rate">
      <span class="gd-slider-val" data-rate-val>0.30%</span>
    </label>
  </div>
  <div class="gd-dp-layout">
    <div>
      <div style="font-size:12px;color:#94a3b8;margin-bottom:6px">40 Representative Strands in the Cluster:</div>
      <div class="gd-choir" data-choir></div>
      <canvas class="gd-curve-canvas" width="440" height="145" data-curve></canvas>
    </div>
    <div>
      <div style="font-size:13px" data-formula><strong>Formula:</strong> <code>(0.9970)<sup>150</sup> = 63.7%</code> in sync</div>
      <div class="gd-meter-bar">
        <div class="gd-m-sync" data-m-sync style="width:63.7%"></div>
        <div class="gd-m-lag" data-m-lag style="width:24.2%"></div>
        <div class="gd-m-lead" data-m-lead style="width:12.1%"></div>
      </div>
      <div style="font-size:11.5px;color:#94a3b8" data-breakdown>63.7% true A · 24.2% lagged T · 12.1% early C</div>
      <div class="gd-pixel-box">
        <div class="gd-pixel" data-pixel style="background:#7ca84c"></div>
        <div style="font-size:12.5px">
          <strong data-pixel-title>Camera sees: Washed-Out Olive Green</strong><br>
          <span style="color:#94a3b8" data-pixel-desc>Over 1/3 of the choir has drifted.</span>
        </div>
      </div>
    </div>
  </div>
</div>
{% </stage> %}

{% <stage title="Visual 4 — Paired-End Architecture (Why You Always See '2×150 bp')" badge="Physical Layout" wide={true}> %}
<div class="gd-wrap">
  <p class="gd-sub">Reading both ends of a ~450-letter fragment avoids the 300-cycle noise cliff while giving algorithms a built-in ruler.</p>
  <div class="gd-pe-diagram">
    <div style="font-size:12px;color:#94a3b8;margin-bottom:4px">One DNA Fragment (~450 base pairs) + Adapters:</div>
    <div class="gd-frag-bar">
      <div class="gd-seg gd-seg-adp">Adapter<br>P5</div>
      <div class="gd-seg gd-seg-r1">Read 1 (150 bp &rarr;)<span style="font-size:10.5px;font-weight:400">Fresh chemistry</span></div>
      <div class="gd-seg gd-seg-mid">Unread Middle (~150 bp)<span style="font-size:10.5px;font-weight:400">Known gap distance!</span></div>
      <div class="gd-seg gd-seg-r2">(&larr; 150 bp) Read 2<span style="font-size:10.5px;font-weight:400">Flipped strand</span></div>
      <div class="gd-seg gd-seg-adp">Adapter<br>P7</div>
    </div>
    <div class="gd-repeat-bridge">
      <div style="font-size:12px;color:#cbd5e1;margin-bottom:8px"><strong>How Paired-End Beats Short Repeats:</strong></div>
      <div class="gd-ref-strip">
        <div class="gd-u-left">Unique DNA (Anchor)</div>
        <div class="gd-u-rep">Repetitive Region (Copy #1 of 50)</div>
        <div class="gd-u-right">Unique DNA</div>
      </div>
      <div class="gd-pair-link">
        <div class="gd-pair-end">Read 1 (Pinned!)</div>
        <div class="gd-pair-dash">~450 bp total span</div>
        <div class="gd-pair-end" style="background:#f59e0b">Read 2 (Rescued!)</div>
      </div>
      <div style="font-size:12px;color:#94a3b8;margin-top:8px">On its own, Read 2 matches 50 identical places in the genome. Because it is tethered ~450 bp away from Read 1, we know <em>exactly</em> which copy of the repeat it belongs to.</div>
    </div>
  </div>
</div>
{% </stage> %}

{% <stage title="Interactive 5 — The Raindrop & Parent-Coin Problem (1× vs. 5× vs. 30×)" badge="Click Coverage Depth" wide={true}> %}
<div class="gd-wrap">
  <p class="gd-sub">Track position <strong>#7</strong> is a real heterozygous difference: <strong style="color:#4ade80">Mom = A</strong>, <strong style="color:#38bdf8">Dad = G</strong>. Watch what happens to gaps, Dad's copy, and random red typos as depth increases.</p>
  <input type="radio" id="gd-cov-1" name="gd-cov" class="gd-radio">
  <input type="radio" id="gd-cov-5" name="gd-cov" class="gd-radio">
  <input type="radio" id="gd-cov-30" name="gd-cov" class="gd-radio" checked>
  <div class="gd-tabs">
    <label for="gd-cov-1" class="gd-tab">1× Coverage (37% Blind)</label>
    <label for="gd-cov-5" class="gd-tab">5× Coverage (Misses Dad)</label>
    <label for="gd-cov-30" class="gd-tab">30× Coverage (Gold Standard)</label>
  </div>
  <div class="gd-panel gd-c1">
    <div class="gd-cov-track">
      <div class="gd-cov-ruler"><div>1</div><div>2</div><div>3</div><div>4</div><div class="gd-gap-hl">5 GAP</div><div class="gd-gap-hl">6 GAP</div><div style="color:#fde68a;font-weight:800">7*</div><div>8</div><div>9</div><div class="gd-gap-hl">10 GAP</div><div>11</div><div>12</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-mom" style="grid-column:1 / 5">Mom read</div><div class="gd-read-bar gd-mom" style="grid-column:7 / 10">Mom (A)</div><div class="gd-read-bar gd-err" style="grid-column:11 / 13">Typo?</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-dad" style="grid-column:2 / 5">Dad read</div></div>
    </div>
    <div class="gd-warn"><strong>Disaster:</strong> 37% of the genome gets ZERO reads (positions 5, 6, 10 are totally blank). At position 7, we only saw Mom's <code>A</code>. At position 11–12, a lone sequencing error looks 100% real!</div>
  </div>
  <div class="gd-panel gd-c5">
    <div class="gd-cov-track">
      <div class="gd-cov-ruler"><div>1</div><div>2</div><div>3</div><div>4</div><div>5</div><div>6</div><div style="color:#fde68a;font-weight:800">7*</div><div>8</div><div>9</div><div>10</div><div>11</div><div>12</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-mom" style="grid-column:1 / 6">Mom</div><div class="gd-read-bar gd-mom" style="grid-column:6 / 11">Mom (A)</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-dad" style="grid-column:2 / 7">Dad</div><div class="gd-read-bar gd-mom" style="grid-column:7 / 12">Mom (A)</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-mom" style="grid-column:3 / 9">Mom (A)</div><div class="gd-read-bar gd-dad" style="grid-column:9 / 13">Dad</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-mom" style="grid-column:5 / 10">Mom (A)</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-mom" style="grid-column:6 / 12">Mom (A)</div></div>
    </div>
    <div class="gd-warn"><strong>Sneaky Failure:</strong> Almost no empty gaps left, <em>but</em> look at position 7*: all 5 random draws happened to come from Mom! Across millions of sites, 5× silently drops hundreds of thousands of real mutations.</div>
  </div>
  <div class="gd-panel gd-c30">
    <div class="gd-cov-track">
      <div class="gd-cov-ruler"><div>1</div><div>2</div><div>3</div><div>4</div><div>5</div><div>6</div><div style="color:#fde68a;font-weight:800">7*</div><div>8</div><div>9</div><div>10</div><div>11</div><div>12</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-mom" style="grid-column:1 / 8">Mom (A) &times; ~15 reads</div><div class="gd-read-bar gd-dad" style="grid-column:8 / 13">Dad</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-dad" style="grid-column:1 / 9">Dad (G) &times; ~15 reads</div><div class="gd-read-bar gd-mom" style="grid-column:9 / 13">Mom</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-mom" style="grid-column:2 / 10">Mom (A)</div><div class="gd-read-bar gd-dad" style="grid-column:10 / 13">Dad</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-dad" style="grid-column:3 / 11">Dad (G)</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-mom" style="grid-column:4 / 12">Mom (A)</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-dad" style="grid-column:5 / 13">Dad (G)</div></div>
      <div class="gd-cov-row"><div class="gd-read-bar gd-err" style="grid-column:7 / 8">1 err</div><div style="grid-column:8 / 13;font-size:11px;color:#fca5a5;padding-left:6px">&larr; 1 typo vs 29 true reads = ignored!</div></div>
    </div>
    <div class="gd-note"><strong>Why 30× Wins:</strong> Poisson chance of an empty gap drops to <code>e⁻³⁰ &approx; 0.0000000000001</code>. Both Mom (~15 reads) and Dad (~15 reads) show up cleanly at position 7*, and stray typos get effortlessly outvoted.</div>
  </div>
</div>
{% </stage> %}

{% <stage title="Interactive 6 — Anatomy of a FASTQ File & Phred (ASCII + 33) Decoder" badge="Data Layout" wide={true}> %}
<div class="gd-wrap">
  <p class="gd-sub">Every character on Line 4 lines up vertically with one DNA base on Line 2. Notice how quality often dips toward the right end (near cycle 150) because of dephasing!</p>
  <div class="gd-fastq">
    <div class="gd-fq-line"><span class="gd-fq-tag gd-t1">1. ID</span><span style="color:#94a3b8">@SEQ_ID:FLOWCELL7:LANE1:TILE1101:X4520:Y8912</span></div>
    <div class="gd-fq-line"><span class="gd-fq-tag gd-t2">2. DNA</span><span style="color:#86efac;letter-spacing:2px">G A T T A C A G T A C C G A T</span></div>
    <div class="gd-fq-line"><span class="gd-fq-tag gd-t3">3. Sep</span><span style="color:#64748b">+</span></div>
    <div class="gd-fq-line"><span class="gd-fq-tag gd-t4">4. Qual</span><span style="color:#e9d5ff;letter-spacing:2px">I I I I I I ? ? ? 5 5 + + ! !</span></div>
  </div>
  <input type="radio" id="gd-q-40" name="gd-q" class="gd-radio">
  <input type="radio" id="gd-q-30" name="gd-q" class="gd-radio" checked>
  <input type="radio" id="gd-q-20" name="gd-q" class="gd-radio">
  <input type="radio" id="gd-q-10" name="gd-q" class="gd-radio">
  <input type="radio" id="gd-q-0" name="gd-q" class="gd-radio">
  <div class="gd-tabs">
    <label for="gd-q-40" class="gd-tab"><code>I</code> (Q40 — Elite)</label>
    <label for="gd-q-30" class="gd-tab"><code>?</code> (Q30 — Standard)</label>
    <label for="gd-q-20" class="gd-tab"><code>5</code> (Q20 — Okay)</label>
    <label for="gd-q-10" class="gd-tab"><code>+</code> (Q10 — Sketchy)</label>
    <label for="gd-q-0" class="gd-tab"><code>!</code> (Q0 — Pure Guess)</label>
  </div>
  <div class="gd-panel gd-q40">
    <div class="gd-stat-grid">
      <div class="gd-stat"><div class="gd-stat-val" style="color:#4ade80">I</div><div class="gd-stat-lbl">ASCII 73 &minus; 33 = Q40</div></div>
      <div class="gd-stat"><div class="gd-stat-val">1 in 10,000</div><div class="gd-stat-lbl">Error Probability</div></div>
      <div class="gd-stat"><div class="gd-stat-val" style="color:#4ade80">99.99%</div><div class="gd-stat-lbl">Base Accuracy</div></div>
    </div>
  </div>
  <div class="gd-panel gd-q30">
    <div class="gd-stat-grid">
      <div class="gd-stat"><div class="gd-stat-val" style="color:#38bdf8">?</div><div class="gd-stat-lbl">ASCII 63 &minus; 33 = Q30</div></div>
      <div class="gd-stat"><div class="gd-stat-val">1 in 1,000</div><div class="gd-stat-lbl">Error Probability</div></div>
      <div class="gd-stat"><div class="gd-stat-val" style="color:#38bdf8">99.9%</div><div class="gd-stat-lbl">Industry Benchmark</div></div>
    </div>
  </div>
  <div class="gd-panel gd-q20">
    <div class="gd-stat-grid">
      <div class="gd-stat"><div class="gd-stat-val" style="color:#fde68a">5</div><div class="gd-stat-lbl">ASCII 53 &minus; 33 = Q20</div></div>
      <div class="gd-stat"><div class="gd-stat-val">1 in 100</div><div class="gd-stat-lbl">Error Probability</div></div>
      <div class="gd-stat"><div class="gd-stat-val" style="color:#fde68a">99.0%</div><div class="gd-stat-lbl">Usable With Depth</div></div>
    </div>
  </div>
  <div class="gd-panel gd-q10">
    <div class="gd-stat-grid">
      <div class="gd-stat"><div class="gd-stat-val" style="color:#fb923c">+</div><div class="gd-stat-lbl">ASCII 43 &minus; 33 = Q10</div></div>
      <div class="gd-stat"><div class="gd-stat-val">1 in 10</div><div class="gd-stat-lbl">Error Probability</div></div>
      <div class="gd-stat"><div class="gd-stat-val" style="color:#fb923c">90.0%</div><div class="gd-stat-lbl">Usually Trimmed</div></div>
    </div>
  </div>
  <div class="gd-panel gd-q0">
    <div class="gd-stat-grid">
      <div class="gd-stat"><div class="gd-stat-val" style="color:#ef4444">!</div><div class="gd-stat-lbl">ASCII 33 &minus; 33 = Q0</div></div>
      <div class="gd-stat"><div class="gd-stat-val">100%</div><div class="gd-stat-lbl">No Confidence</div></div>
      <div class="gd-stat"><div class="gd-stat-val" style="color:#ef4444">0%</div><div class="gd-stat-lbl">Discard / Mask</div></div>
    </div>
  </div>
</div>
{% </stage> %}

{% <stage title="Interactive 7A — Burrows-Wheeler Transform (How to Index 3 Billion Letters)" badge="Data Structure" wide={true}> %}
<div class="gd-wrap">
  <p class="gd-sub">Watch how sorting all rotations of <code>CATCAT$</code> turns raw DNA into a compressed, instant-search index.</p>
  <input type="radio" id="gd-bwt-1" name="gd-bwt" class="gd-radio" checked>
  <input type="radio" id="gd-bwt-2" name="gd-bwt" class="gd-radio">
  <input type="radio" id="gd-bwt-3" name="gd-bwt" class="gd-radio">
  <input type="radio" id="gd-bwt-4" name="gd-bwt" class="gd-radio">
  <div class="gd-tabs">
    <label for="gd-bwt-1" class="gd-tab">1. All Rotations</label>
    <label for="gd-bwt-2" class="gd-tab">2. Sort Alphabetically</label>
    <label for="gd-bwt-3" class="gd-tab">3. Extract BWT Column</label>
    <label for="gd-bwt-4" class="gd-tab">4. Instant Search ("CAT")</label>
  </div>
  <div class="gd-panel gd-b1">
    <table class="gd-bwt-table">
      <thead><tr><th>Shift</th><th>Wrap-around Rotation of <code>CATCAT$</code></th></tr></thead>
      <tbody>
        <tr><td>0</td><td><code>CATCAT$</code></td></tr>
        <tr><td>1</td><td><code>ATCAT$C</code></td></tr>
        <tr><td>2</td><td><code>TCAT$CA</code></td></tr>
        <tr><td>3</td><td><code>CAT$CAT</code></td></tr>
        <tr><td>4</td><td><code>AT$CATC</code></td></tr>
        <tr><td>5</td><td><code>T$CATCA</code></td></tr>
        <tr><td>6</td><td><code>$CATCAT</code></td></tr>
      </tbody>
    </table>
    <div class="gd-note">Notice that every letter in the <strong>Last column</strong> sits immediately <em>before</em> the letter in the <strong>First column</strong> in the original genome!</div>
  </div>
  <div class="gd-panel gd-b2">
    <table class="gd-bwt-table">
      <thead><tr><th>Row</th><th class="gd-col-f">First (F)</th><th>Middle</th><th class="gd-col-l">Last (L = BWT)</th></tr></thead>
      <tbody>
        <tr><td>1</td><td class="gd-col-f">$</td><td>CATCA</td><td class="gd-col-l">T</td></tr>
        <tr><td>2</td><td class="gd-col-f">A</td><td>T$CAT</td><td class="gd-col-l">C</td></tr>
        <tr><td>3</td><td class="gd-col-f">A</td><td>TCAT$</td><td class="gd-col-l">C</td></tr>
        <tr><td>4</td><td class="gd-col-f">C</td><td>AT$CA</td><td class="gd-col-l">T</td></tr>
        <tr><td>5</td><td class="gd-col-f">C</td><td>ATCAT</td><td class="gd-col-l">$</td></tr>
        <tr><td>6</td><td class="gd-col-f">T</td><td>$CATC</td><td class="gd-col-l">A</td></tr>
        <tr><td>7</td><td class="gd-col-f">T</td><td>CAT$C</td><td class="gd-col-l">A</td></tr>
      </tbody>
    </table>
    <div class="gd-note">Sorting puts identical suffixes next to each other (<code>AT...</code>, <code>CAT...</code>). Because repeated words share the same preceding letters, the <strong>Last column</strong> magically clumps into runs: <code>C, C</code> and <code>A, A</code>!</div>
  </div>
  <div class="gd-panel gd-b3">
    <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;margin-bottom:10px">
      <span style="font-size:12.5px;color:#94a3b8">Stored BWT String (Last Column only):</span>
      <span class="gd-base gd-b-t">T</span><span class="gd-base gd-b-c">C</span><span class="gd-base gd-b-c">C</span><span class="gd-base gd-b-t">T</span><span class="gd-base gd-b-gap">$</span><span class="gd-base gd-b-a">A</span><span class="gd-base gd-b-a">A</span>
    </div>
    <div class="gd-note">You can throw away the giant middle table! The <strong>First column</strong> is just sorted letters (<code>$ A A C C T T</code>), and the <strong>Last column</strong> compresses tightly with run-length encoding — yet holds 100% of the information needed to rebuild the genome OR search it!</div>
  </div>
  <div class="gd-panel gd-b4">
    <div style="font-size:13px;line-height:1.8">
      <div><strong>Goal:</strong> Find all occurrences of <code>CAT</code> by walking <em>backwards</em> (<code>T</code> &rarr; <code>A</code> &rarr; <code>C</code>):</div>
      <div>1. Start at all rows beginning with <strong style="color:#7dd3fc">T</strong> &rarr; <strong>Rows 6–7</strong>. Look at their Last column: two <strong style="color:#e9d5ff">A</strong>s (1st &amp; 2nd A).</div>
      <div>2. Jump to the 1st &amp; 2nd <strong style="color:#7dd3fc">A</strong> in First column &rarr; <strong>Rows 2–3</strong>. Their Last column: two <strong style="color:#e9d5ff">C</strong>s (1st &amp; 2nd C).</div>
      <div>3. Jump to the 1st &amp; 2nd <strong style="color:#7dd3fc">C</strong> in First column &rarr; <strong>Rows 4–5</strong> (<code>CAT$CAT</code> and <code>CATCAT$</code>).</div>
    </div>
    <div class="gd-note"><strong>Result: 2 exact hits found in 3 hops!</strong> Even in a 3-billion-letter genome, searching a 20-letter exact "seed" takes just 20 hops — turning <strong>57 years into minutes</strong>.</div>
  </div>
</div>
{% </stage> %}

{% <stage title="Visual 7A-2 — How Seed-and-Extend Finds a Mutated Read in Milliseconds" badge="2-Step Procedure" wide={true} caption="Instead of running slow dynamic programming across 3 billion letters, BWT exact seeds teleport the aligner straight to the right neighborhood."> %}
<div class="gd-wrap">
  <svg class="gd-fc-svg" viewBox="0 0 760 198" role="img" aria-label="Diagram of Seed-and-Extend alignment: a 150 bp read containing a mutation is split into 20 bp seeds, an exact seed matches instantaneously via the BWT index to a candidate coordinate on Chromosome 7, and dynamic programming aligns the full 150 bp read across the mutation">
    <rect x="20" y="20" width="230" height="72" rx="9" fill="#0f172a" stroke="#38bdf8" stroke-width="1.5"/>
    <text x="135" y="40" fill="#7dd3fc" font-size="11.5" font-weight="800" text-anchor="middle">STEP 1: CHOP INTO SEEDS</text>
    <rect x="34" y="52" width="60" height="24" rx="4" fill="#22c55e" fill-opacity="0.3" stroke="#4ade80"/><text x="64" y="68" fill="#bbf7d0" font-size="10.5" font-weight="700" text-anchor="middle">Seed 1 ✓</text>
    <rect x="102" y="52" width="62" height="24" rx="4" fill="#ef4444" fill-opacity="0.25" stroke="#fca5a5"/><text x="133" y="68" fill="#fca5a5" font-size="10" text-anchor="middle">SNP here &times;</text>
    <rect x="172" y="52" width="64" height="24" rx="4" fill="#22c55e" fill-opacity="0.3" stroke="#4ade80"/><text x="204" y="68" fill="#bbf7d0" font-size="10.5" font-weight="700" text-anchor="middle">Seed 3 ✓</text>
    <path d="M254 56 L290 56" stroke="#38bdf8" stroke-width="2.5"/><polygon points="292,56 284,51 284,61" fill="#38bdf8"/>
    <rect x="296" y="20" width="200" height="72" rx="9" fill="#0f172a" stroke="#a855f7" stroke-width="1.5"/>
    <text x="396" y="40" fill="#e9d5ff" font-size="11.5" font-weight="800" text-anchor="middle">STEP 2: BWT INSTANT JUMP</text>
    <text x="396" y="60" fill="#f8fafc" font-size="11.5" text-anchor="middle">20 hops in 1.5 GB index &rarr;</text>
    <text x="396" y="78" fill="#86efac" font-size="11" font-family="ui-monospace,monospace" text-anchor="middle">Chr7: 117,548,600</text>
    <path d="M500 56 L536 56" stroke="#c084fc" stroke-width="2.5"/><polygon points="538,56 530,51 530,61" fill="#c084fc"/>
    <rect x="542" y="20" width="198" height="72" rx="9" fill="#0f172a" stroke="#f59e0b" stroke-width="1.5"/>
    <text x="641" y="40" fill="#fde68a" font-size="11.5" font-weight="800" text-anchor="middle">STEP 3: EXTEND (DP GRID)</text>
    <text x="641" y="60" fill="#cbd5e1" font-size="11" text-anchor="middle">Align full 150 bp locally,</text>
    <text x="641" y="78" fill="#fde68a" font-size="11" text-anchor="middle">scoring typos &amp; gaps cleanly</text>
    <rect x="20" y="116" width="720" height="64" rx="9" fill="#020617" stroke="#334155"/>
    <text x="38" y="138" fill="#94a3b8" font-size="11" font-family="ui-monospace,monospace">Ref  (3B bp): ... G A T T A C A G T A <tspan fill="#fde68a" font-weight="700">C</tspan> C G A T G C T A G ...</text>
    <text x="38" y="160" fill="#86efac" font-size="11" font-family="ui-monospace,monospace">Read (150bp):     <tspan fill="#4ade80" font-weight="700">G A T T A C</tspan> A G T A <tspan fill="#ef4444" font-weight="700">T</tspan> C <tspan fill="#4ade80" font-weight="700">G A T G C T</tspan> (pinned by Seeds 1 &amp; 3!)</text>
  </svg>
</div>
{% </stage> %}

{% <stage title="Visual 7B — Dynamic Programming Alignment Grid (Handling Deletions & Typos)" badge="Algorithm Layout" wide={true}> %}
<div class="gd-wrap">
  <p class="gd-sub">Aligning Reference <code>GATTAC</code> (top) against your Read <code>GATAC</code> (left — missing one <code>T</code>). Follow the green/gold minimum-cost path from top-left to bottom-right.</p>
  <div class="gd-dp-grid">
    <div class="gd-cell gd-cell-hdr"> </div><div class="gd-cell gd-cell-hdr">-</div><div class="gd-cell gd-cell-hdr">G</div><div class="gd-cell gd-cell-hdr">A</div><div class="gd-cell gd-cell-hdr">T</div><div class="gd-cell gd-cell-hdr">T</div><div class="gd-cell gd-cell-hdr">A</div><div class="gd-cell gd-cell-hdr">C</div>
    <div class="gd-cell gd-cell-hdr">-</div><div class="gd-cell gd-cell-path">0</div><div class="gd-cell">1</div><div class="gd-cell">2</div><div class="gd-cell">3</div><div class="gd-cell">4</div><div class="gd-cell">5</div><div class="gd-cell">6</div>
    <div class="gd-cell gd-cell-hdr">G</div><div class="gd-cell">1</div><div class="gd-cell gd-cell-path">0</div><div class="gd-cell">1</div><div class="gd-cell">2</div><div class="gd-cell">3</div><div class="gd-cell">4</div><div class="gd-cell">5</div>
    <div class="gd-cell gd-cell-hdr">A</div><div class="gd-cell">2</div><div class="gd-cell">1</div><div class="gd-cell gd-cell-path">0</div><div class="gd-cell">1</div><div class="gd-cell">2</div><div class="gd-cell">3</div><div class="gd-cell">4</div>
    <div class="gd-cell gd-cell-hdr">T</div><div class="gd-cell">3</div><div class="gd-cell">2</div><div class="gd-cell">1</div><div class="gd-cell gd-cell-path">0</div><div class="gd-cell gd-cell-gap">1 &rarr;</div><div class="gd-cell">2</div><div class="gd-cell">3</div>
    <div class="gd-cell gd-cell-hdr">A</div><div class="gd-cell">4</div><div class="gd-cell">3</div><div class="gd-cell">2</div><div class="gd-cell">1</div><div class="gd-cell">1</div><div class="gd-cell gd-cell-path">1</div><div class="gd-cell">2</div>
    <div class="gd-cell gd-cell-hdr">C</div><div class="gd-cell">5</div><div class="gd-cell">4</div><div class="gd-cell">3</div><div class="gd-cell">2</div><div class="gd-cell">2</div><div class="gd-cell">2</div><div class="gd-cell gd-cell-path">1</div>
  </div>
  <div style="margin-top:10px;font-family:ui-monospace,monospace;font-size:13px;background:#020617;padding:10px 12px;border-radius:8px;border:1px solid #334155">
    <div>Ref : <span style="color:#86efac">G A T</span> <span style="color:#fde68a">T</span> <span style="color:#86efac">A C</span></div>
    <div>Read: <span style="color:#86efac">G A T</span> <span style="color:#fde68a">-</span> <span style="color:#86efac">A C</span> &nbsp; <span style="color:#94a3b8">(Total edit cost = 1: one deleted T!)</span></div>
  </div>
</div>
{% </stage> %}

{% <stage title="Visual 7C — De Bruijn Graph Assembly & The Repeat Roundabout" badge="Graph Algorithm" wide={true}> %}
<div class="gd-wrap">
  <p class="gd-sub">Chopping reads into 3-mers turns an impossible puzzle into a straight one-way road — until a long repeat creates an uncountable loop.</p>
  <div style="font-size:12px;color:#86efac;font-weight:700">1. Unique DNA: Clean One-Way Highway (Reconstructs <code>ATGCGTAC</code>)</div>
  <div class="gd-dbg-flow">
    <div class="gd-node">AT</div><div class="gd-edge"><span>ATG</span><span>&rarr;</span></div>
    <div class="gd-node">TG</div><div class="gd-edge"><span>TGC</span><span>&rarr;</span></div>
    <div class="gd-node">GC</div><div class="gd-edge"><span>GCG</span><span>&rarr;</span></div>
    <div class="gd-node">CG</div><div class="gd-edge"><span>CGT</span><span>&rarr;</span></div>
    <div class="gd-node">GT</div><div class="gd-edge"><span>GTA</span><span>&rarr;</span></div>
    <div class="gd-node">TA</div><div class="gd-edge"><span>TAC</span><span>&rarr;</span></div>
    <div class="gd-node">AC</div>
  </div>
  <div class="gd-loop-box">
    <div style="font-size:12px;color:#fca5a5;font-weight:700;width:100%">2. Repetitive DNA Longer Than Read Length: The Roundabout Trap</div>
    <div class="gd-node">AT</div><span style="color:#94a3b8">&rarr;</span>
    <div class="gd-loop-ring">CG &harr; GC &nbsp;(?? laps)</div><span style="color:#94a3b8">&rarr;</span>
    <div class="gd-node">TA</div>
    <div style="font-size:12px;color:#cbd5e1;flex:1;min-width:200px">Is the true genome <code>AT<strong>CGCG</strong>TA</code>, <code>AT<strong>CGCGCG</strong>TA</code>, or <code>AT<strong>CGCGCGCGCG</strong>TA</code>? Unless a single read bridges from <code>AT</code> all the way to <code>TA</code>, short reads can't tell!</div>
  </div>
</div>
{% </stage> %}

{% <stage title="Visual 8 — The Pileup Matrix (How Software Calls Real Variants vs. Noise)" badge="BAM → VCF" wide={true}> %}
<div class="gd-wrap">
  <p class="gd-sub">Each row below is one aligned read stacked beneath the Reference Genome. Inspect Columns 3, 6, 8–9, and 11.</p>
  <div class="gd-pileup">
    <div class="gd-pu-row"><div class="gd-pu-lbl" style="color:#fff;font-weight:700">Reference</div><div class="gd-pu-c gd-pu-ref">G</div><div class="gd-pu-c gd-pu-ref">A</div><div class="gd-pu-c gd-pu-ref">C</div><div class="gd-pu-c gd-pu-ref">T</div><div class="gd-pu-c gd-pu-ref">G</div><div class="gd-pu-c gd-pu-ref">A</div><div class="gd-pu-c gd-pu-ref">T</div><div class="gd-pu-c gd-pu-ref">C</div><div class="gd-pu-c gd-pu-ref">G</div><div class="gd-pu-c gd-pu-ref">A</div><div class="gd-pu-c gd-pu-ref">T</div><div class="gd-pu-c gd-pu-ref">G</div></div>
    <div class="gd-pu-row"><div class="gd-pu-lbl">Read 1</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c gd-pu-hom">T</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c">T</div><div class="gd-pu-c gd-pu-del">-</div><div class="gd-pu-c gd-pu-del">-</div><div class="gd-pu-c">A</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div></div>
    <div class="gd-pu-row"><div class="gd-pu-lbl">Read 2</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c gd-pu-hom">T</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div><div class="gd-pu-c gd-pu-snp">G</div><div class="gd-pu-c">T</div><div class="gd-pu-c">C</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div></div>
    <div class="gd-pu-row"><div class="gd-pu-lbl">Read 3</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c gd-pu-hom">T</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c">T</div><div class="gd-pu-c gd-pu-del">-</div><div class="gd-pu-c gd-pu-del">-</div><div class="gd-pu-c">A</div><div class="gd-pu-c gd-pu-err">C</div><div class="gd-pu-c">G</div></div>
    <div class="gd-pu-row"><div class="gd-pu-lbl">Read 4</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c gd-pu-hom">T</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div><div class="gd-pu-c gd-pu-snp">G</div><div class="gd-pu-c">T</div><div class="gd-pu-c">C</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div></div>
    <div class="gd-pu-row"><div class="gd-pu-lbl">Read 5</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c gd-pu-hom">T</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c">T</div><div class="gd-pu-c gd-pu-del">-</div><div class="gd-pu-c gd-pu-del">-</div><div class="gd-pu-c">A</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div></div>
    <div class="gd-pu-row"><div class="gd-pu-lbl">Read 6</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c gd-pu-hom">T</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div><div class="gd-pu-c gd-pu-snp">G</div><div class="gd-pu-c">T</div><div class="gd-pu-c">C</div><div class="gd-pu-c">G</div><div class="gd-pu-c">A</div><div class="gd-pu-c">T</div><div class="gd-pu-c">G</div></div>
  </div>
  <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(175px,1fr));gap:8px;margin-top:12px;font-size:12px">
    <div style="background:#0f172a;padding:8px 10px;border-radius:8px;border-left:3px solid #a855f7"><strong>Col 3 (C&rarr;T, 6/6):</strong> Homozygous SNP (both parents).</div>
    <div style="background:#0f172a;padding:8px 10px;border-radius:8px;border-left:3px solid #38bdf8"><strong>Col 6 (A&rarr;G, 3/6):</strong> Heterozygous SNP (1 parent).</div>
    <div style="background:#0f172a;padding:8px 10px;border-radius:8px;border-left:3px solid #f59e0b"><strong>Col 8–9 (CG&rarr;--):</strong> 2-letter Deletion (1 parent).</div>
    <div style="background:#0f172a;padding:8px 10px;border-radius:8px;border-left:3px solid #ef4444"><strong>Col 11 (T&rarr;C, 1/6):</strong> Lone typo &rarr; Ignored!</div>
  </div>
</div>
{% </stage> %}

{% <stage title="Visual 9A — How Long-Read Machines Smash the 150-bp Ceiling (No Cluster, No Cycles!)" badge="Single-Molecule Physics" wide={true} caption="Both PacBio and Oxford Nanopore read ONE single DNA strand continuously — eliminating the 1,000-strand choir and dephasing completely."> %}
<div class="gd-wrap">
  <svg class="gd-fc-svg" viewBox="0 0 760 225" role="img" aria-label="Side-by-side comparison of PacBio HiFi zero-mode waveguide reading one DNA molecule with real-time laser flashes versus Oxford Nanopore pulling a single DNA strand through a protein nanopore while measuring electrical current changes">
    <rect x="16" y="16" width="354" height="194" rx="10" fill="#0f172a" stroke="#a855f7" stroke-width="1.5"/>
    <text x="193" y="38" fill="#e9d5ff" font-size="13" font-weight="700" text-anchor="middle">1. PacBio HiFi (Single-Enzyme Light Well)</text>
    <rect x="86" y="54" width="60" height="92" fill="#334155" stroke="#64748b"/>
    <rect x="240" y="54" width="60" height="92" fill="#334155" stroke="#64748b"/>
    <rect x="86" y="146" width="214" height="16" fill="#0ea5e9" fill-opacity="0.22" stroke="#38bdf8"/>
    <ellipse cx="193" cy="134" rx="22" ry="12" fill="#a855f7" fill-opacity="0.45" stroke="#c084fc" stroke-width="2"/>
    <text x="193" y="138" fill="#fff" font-size="9.5" font-weight="700" text-anchor="middle">1 Enzyme</text>
    <path d="M168 126 C155 76, 231 76, 218 126" fill="none" stroke="#4ade80" stroke-width="3"/>
    <circle cx="193" cy="120" r="6" fill="#22c55e" stroke="#ffffff" stroke-width="1.5"/>
    <text x="193" y="72" fill="#86efac" font-size="10.5" font-weight="700" text-anchor="middle">1 continuous DNA loop</text>
    <text x="193" y="182" fill="#cbd5e1" font-size="11" text-anchor="middle">Metal well (&lt;100 nm) blocks background light:</text>
    <text x="193" y="198" fill="#94a3b8" font-size="10.5" text-anchor="middle">camera films 1 enzyme flashing live (15–25k bp!)</text>
    <rect x="390" y="16" width="354" height="194" rx="10" fill="#0f172a" stroke="#f59e0b" stroke-width="1.5"/>
    <text x="567" y="38" fill="#fde68a" font-size="13" font-weight="700" text-anchor="middle">2. Oxford Nanopore (Electric Protein Tunnel)</text>
    <rect x="410" y="102" width="106" height="22" rx="4" fill="#334155" stroke="#64748b"/>
    <rect x="576" y="102" width="148" height="22" rx="4" fill="#334155" stroke="#64748b"/>
    <path d="M516 90 L534 102 L534 124 L516 136 Z" fill="#f59e0b" fill-opacity="0.55" stroke="#fde68a"/>
    <path d="M576 90 L558 102 L558 124 L576 136 Z" fill="#f59e0b" fill-opacity="0.55" stroke="#fde68a"/>
    <path d="M546 56 L546 158" stroke="#4ade80" stroke-width="4" stroke-dasharray="6 3"/>
    <circle cx="546" cy="84" r="10" fill="#38bdf8" fill-opacity="0.4" stroke="#7dd3fc"/>
    <text x="456" y="84" fill="#7dd3fc" font-size="10" font-weight="700" text-anchor="middle">Motor ratchets DNA &rarr;</text>
    <rect x="604" y="54" width="122" height="40" rx="6" fill="#020617" stroke="#475569"/>
    <polyline points="612,82 628,82 628,66 648,66 648,78 668,78 668,62 690,62 690,85 718,85" fill="none" stroke="#f59e0b" stroke-width="2"/>
    <text x="665" y="150" fill="#fde68a" font-size="10.5" font-weight="700" text-anchor="middle">Live Current (pA)</text>
    <text x="567" y="182" fill="#cbd5e1" font-size="11" text-anchor="middle">No lasers, no dyes, no chemical cycles:</text>
    <text x="567" y="198" fill="#94a3b8" font-size="10.5" text-anchor="middle">each base shifts electrical current (10k–4M bp!)</text>
  </svg>
</div>
{% </stage> %}

{{ <frame src="oxford-nanopore-minion-usb.jpg" alt="An Oxford Nanopore MinION DNA sequencer opened to reveal its miniature flow cell chip, plugged directly into a MacBook laptop via a single USB cable on a workbench." caption="Compare this to the mini-fridge-sized NovaSeq 6000 above: an **Oxford Nanopore MinION** plugged straight into a MacBook over USB. *(Photo: Ciro Santilli, CC BY-SA 4.0, Wikimedia Commons)*" width={1200} height={1600} compact={true} tone="auto" /> }}

{{ <link_card url="https://bradleywoolf.com/projects/sequencing-my-own-dna-at-home" title="Sequencing My Own DNA at Home" desc="A real-world kitchen-table walkthrough of extracting cheek DNA, running an Oxford Nanopore MinION over USB, and analyzing the resulting VCF genome." source="bradleywoolf.com" /> }}

{% <stage title="Visual 9 — Three Ways to Decode DNA (Comparing the Root Trade-offs)" badge="Technology Map" wide={true}> %}
<div class="gd-wrap">
  <div class="gd-tech-grid">
    <div class="gd-tech-card">
      <div style="font-size:13.5px;font-weight:800;color:#38bdf8">Illumina (Short-Read SBS)</div>
      <div style="font-size:11.5px;color:#94a3b8;margin-top:2px">1,000-strand cluster &middot; Stop-and-go flashes</div>
      <div style="font-size:12px;margin-top:10px">Read Length: <strong>150 bp (2&times;150)</strong></div>
      <div class="gd-tech-bar"><div class="gd-tech-fill" style="width:4%;background:#38bdf8"></div></div>
      <div style="font-size:12px">Cost Efficiency: <strong>Highest ($/base)</strong></div>
      <div class="gd-tech-bar"><div class="gd-tech-fill" style="width:98%;background:#22c55e"></div></div>
      <div style="font-size:11.5px;color:#cbd5e1;margin-top:8px"><em>Best for:</em> Cheap, massive-scale clinical &amp; population sequencing.</div>
    </div>
    <div class="gd-tech-card">
      <div style="font-size:13.5px;font-weight:800;color:#a855f7">PacBio HiFi</div>
      <div style="font-size:11.5px;color:#94a3b8;margin-top:2px">Single enzyme &middot; Real-time light well</div>
      <div style="font-size:12px;margin-top:10px">Read Length: <strong>~15,000–25,000 bp</strong></div>
      <div class="gd-tech-bar"><div class="gd-tech-fill" style="width:45%;background:#a855f7"></div></div>
      <div style="font-size:12px">Repeat Solving: <strong>Very High</strong></div>
      <div class="gd-tech-bar"><div class="gd-tech-fill" style="width:88%;background:#22c55e"></div></div>
      <div style="font-size:11.5px;color:#cbd5e1;margin-top:8px"><em>Best for:</em> Ultra-accurate complete genomes &amp; complex structural mutations.</div>
    </div>
    <div class="gd-tech-card">
      <div style="font-size:13.5px;font-weight:800;color:#f59e0b">Oxford Nanopore</div>
      <div style="font-size:11.5px;color:#94a3b8;margin-top:2px">Single strand &middot; Electrical current pore</div>
      <div style="font-size:12px;margin-top:10px">Read Length: <strong>10k – 2,000,000+ bp</strong></div>
      <div class="gd-tech-bar"><div class="gd-tech-fill" style="width:100%;background:#f59e0b"></div></div>
      <div style="font-size:12px">Portability: <strong>USB-stick sized!</strong></div>
      <div class="gd-tech-bar"><div class="gd-tech-fill" style="width:95%;background:#22c55e"></div></div>
      <div style="font-size:11.5px;color:#cbd5e1;margin-top:8px"><em>Best for:</em> Ultra-long repeats, field outbreaks, &amp; reading raw DNA live.</div>
    </div>
  </div>
</div>
{% </stage> %}
