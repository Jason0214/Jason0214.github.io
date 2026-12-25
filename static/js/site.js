// Site-wide lightweight UI helpers (theme toggle, reading progress, filters, copy, TOC)
(function () {
  "use strict";

  // 1. Theme toggle
  var toggleBtn = document.getElementById("theme-toggle");
  if (toggleBtn) {
    var syncToggleAria = function () {
      var isDark = (document.documentElement.getAttribute("data-theme") || "light") === "dark";
      toggleBtn.setAttribute("aria-pressed", isDark ? "true" : "false");
    };
    syncToggleAria();
    toggleBtn.addEventListener("click", function () {
      var current = document.documentElement.getAttribute("data-theme") || "light";
      var next = current === "dark" ? "light" : "dark";
      document.documentElement.setAttribute("data-theme", next);
      syncToggleAria();
      try {
        localStorage.setItem("blog-theme", next);
      } catch (e) {}
      window.dispatchEvent(new CustomEvent("blog:theme-change", { detail: { theme: next } }));
    });
  }

  // 2. Reading progress bar
  var progressBar = document.getElementById("read-progress");
  if (progressBar) {
    var ticking = false;
    var updateProgress = function () {
      var doc = document.documentElement;
      var max = doc.scrollHeight - window.innerHeight;
      var pct = max > 0 ? Math.min(100, Math.max(0, (window.scrollY / max) * 100)) : 0;
      progressBar.style.width = pct.toFixed(2) + "%";
      ticking = false;
    };
    window.addEventListener(
      "scroll",
      function () {
        if (!ticking) {
          window.requestAnimationFrame(updateProgress);
          ticking = true;
        }
      },
      { passive: true }
    );
    updateProgress();
  }

  // 3. Copy button on fenced code blocks
  var codeBlocks = document.querySelectorAll(".article-body pre");
  codeBlocks.forEach(function (pre) {
    if (pre.closest(".blog-stage")) return;
    if (pre.querySelector('code[data-lang="mermaid"]')) return;
    var btn = document.createElement("button");
    btn.type = "button";
    btn.className = "code-copy-btn";
    btn.textContent = "Copy";
    btn.setAttribute("aria-label", "Copy code to clipboard");
    var resetTimer = null;
    btn.addEventListener("click", function () {
      var code = pre.querySelector("code");
      var text = code ? code.innerText : pre.innerText;
      if (!navigator.clipboard || !navigator.clipboard.writeText) return;
      navigator.clipboard
        .writeText(text)
        .then(function () {
          btn.textContent = "Copied";
          btn.classList.add("is-copied");
          if (resetTimer) clearTimeout(resetTimer);
          resetTimer = setTimeout(function () {
            btn.textContent = "Copy";
            btn.classList.remove("is-copied");
            resetTimer = null;
          }, 1600);
        })
        .catch(function () {});
    });
    pre.appendChild(btn);
  });

  // 5. Sticky TOC active heading spy (handles bottom-most headings cleanly)
  var tocLinks = document.querySelectorAll(".article-toc a");
  if (tocLinks.length > 0) {
    var linkById = new Map();
    var headings = [];
    tocLinks.forEach(function (a) {
      var hash = a.getAttribute("href") || "";
      var idx = hash.indexOf("#");
      if (idx === -1) return;
      var id = hash.slice(idx + 1);
      try {
        id = decodeURIComponent(id);
      } catch (e) {}
      var el = document.getElementById(id);
      if (el) {
        linkById.set(id, a);
        headings.push(el);
      }
    });

    if (headings.length > 0) {
      var tocTicking = false;
      var updateToc = function () {
        var doc = document.documentElement;
        var atBottom = window.innerHeight + window.scrollY >= doc.scrollHeight - 24;
        var activeId = headings[0].id;
        if (atBottom) {
          activeId = headings[headings.length - 1].id;
        } else {
          for (var i = 0; i < headings.length; i++) {
            if (headings[i].getBoundingClientRect().top <= 104) {
              activeId = headings[i].id;
            } else {
              break;
            }
          }
        }
        linkById.forEach(function (link, id) {
          link.classList.toggle("is-active", id === activeId);
        });
        tocTicking = false;
      };
      window.addEventListener(
        "scroll",
        function () {
          if (!tocTicking) {
            window.requestAnimationFrame(updateToc);
            tocTicking = true;
          }
        },
        { passive: true }
      );
      updateToc();
    }
  }
})();
