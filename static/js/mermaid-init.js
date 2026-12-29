// Auto-renders fenced ```mermaid blocks using the self-hosted minimal Mermaid bundle
// and re-renders cleanly on Light / Dark theme toggles.
(function () {
  "use strict";

  var mermaid = window.mermaidMinimal && (window.mermaidMinimal.default || window.mermaidMinimal);
  var themeProvider = window.BlogMermaidTheme;
  if (!mermaid || typeof mermaid.render !== "function" || !themeProvider) return;

  var codeNodes = document.querySelectorAll('.article-body pre > code[data-lang="mermaid"]');
  if (!codeNodes.length) return;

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
    mermaid.initialize(themeProvider.getThemeConfig(theme));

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
