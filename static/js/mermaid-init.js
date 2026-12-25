// Auto-renders fenced ```mermaid blocks using the self-hosted minimal Mermaid bundle
// and re-renders cleanly on Light / Dark theme toggles.
(function () {
  "use strict";

  var mermaid = window.mermaidMinimal && (window.mermaidMinimal.default || window.mermaidMinimal);
  if (!mermaid || typeof mermaid.render !== "function") return;

  var codeNodes = document.querySelectorAll('.article-body pre > code[data-lang="mermaid"]');
  if (!codeNodes.length) return;

  var FONT_STACK =
    '-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Noto Sans CJK SC", sans-serif';

  var getThemeConfig = function (theme) {
    var dark = theme === "dark";
    return {
      startOnLoad: false,
      securityLevel: "strict",
      theme: "base",
      fontFamily: FONT_STACK,
      flowchart: {
        htmlLabels: true,
        curve: "basis",
        padding: 14,
        nodeSpacing: 36,
        rankSpacing: 44,
      },
      themeVariables: dark
        ? {
            darkMode: true,
            background: "transparent",
            fontFamily: FONT_STACK,
            fontSize: "14px",
            primaryColor: "#16202c",
            primaryTextColor: "#e2e8f0",
            primaryBorderColor: "#334155",
            secondaryColor: "#131c26",
            secondaryTextColor: "#cbd5e1",
            secondaryBorderColor: "#2a3b52",
            tertiaryColor: "#0f1724",
            tertiaryTextColor: "#cbd5e1",
            tertiaryBorderColor: "#26354d",
            lineColor: "#94a3b8",
            textColor: "#e2e8f0",
            edgeLabelBackground: "#131c26",
            clusterBkg: "#0f1724",
            clusterBorder: "#2a3b52",
            nodeBorder: "#334155",
            mainBkg: "#16202c",
          }
        : {
            darkMode: false,
            background: "transparent",
            fontFamily: FONT_STACK,
            fontSize: "14px",
            primaryColor: "#ffffff",
            primaryTextColor: "#18232f",
            primaryBorderColor: "#cbd5e1",
            secondaryColor: "#f6f5f0",
            secondaryTextColor: "#2c3e50",
            secondaryBorderColor: "#cbd5e1",
            tertiaryColor: "#faf9f6",
            tertiaryTextColor: "#2c3e50",
            tertiaryBorderColor: "#d6d3cb",
            lineColor: "#64748b",
            textColor: "#18232f",
            edgeLabelBackground: "#f1efe9",
            clusterBkg: "#faf9f6",
            clusterBorder: "#cbd5e1",
            nodeBorder: "#cbd5e1",
            mainBkg: "#ffffff",
          },
    };
  };

  var items = [];
  codeNodes.forEach(function (codeEl) {
    var pre = codeEl.parentElement;
    if (!pre || !pre.parentNode) return;
    var source = codeEl.textContent.trim();
    if (!source) return;

    var figure = document.createElement("figure");
    figure.className = "blog-mermaid is-wide";
    figure.setAttribute("data-mermaid-diagram", "");
    pre.parentNode.insertBefore(figure, pre);
    pre.hidden = true;

    items.push({ source: source, figure: figure, fallbackPre: pre });
  });

  if (!items.length) return;

  var renderPass = 0;
  var renderAll = function (theme) {
    var pass = ++renderPass;
    mermaid.initialize(getThemeConfig(theme));

    items.forEach(function (item, idx) {
      var id = "blog-mmd-" + idx + "-" + pass;
      mermaid
        .render(id, item.source)
        .then(function (res) {
          if (pass !== renderPass) return;
          item.figure.innerHTML = res.svg;
          if (typeof res.bindFunctions === "function") {
            res.bindFunctions(item.figure);
          }
          item.fallbackPre.hidden = true;
          item.figure.hidden = false;
        })
        .catch(function (err) {
          if (pass !== renderPass) return;
          console.error("Mermaid render failed:", err);
          item.figure.hidden = true;
          item.fallbackPre.hidden = false;
        });
    });
  };

  var currentTheme = document.documentElement.getAttribute("data-theme") || "light";
  renderAll(currentTheme);

  window.addEventListener("blog:theme-change", function (ev) {
    var next = (ev && ev.detail && ev.detail.theme) || document.documentElement.getAttribute("data-theme") || "light";
    renderAll(next);
  });
})();
