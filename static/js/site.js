// Site-wide lightweight UI helpers (theme toggle, reading progress, filters, copy, TOC)
(function () {
  "use strict";

  var isZh = (document.documentElement.getAttribute("data-lang") || document.documentElement.getAttribute("lang") || "").toLowerCase().indexOf("zh") === 0;
  var i18n = isZh
    ? {
        copy: "复制",
        copied: "已复制",
        copyAria: "复制代码到剪贴板",
        fit: "适应",
        imgPreview: "图片预览",
        toggleActualSize: "切换原始尺寸",
        closePreview: "关闭预览",
      }
    : {
        copy: "Copy",
        copied: "Copied",
        copyAria: "Copy code to clipboard",
        fit: "Fit",
        imgPreview: "Image preview",
        toggleActualSize: "Toggle actual size",
        closePreview: "Close image preview",
      };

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

  // 1b. Language toggle (persist explicit user preference on primary click only)
  var langToggle = document.getElementById("lang-toggle");
  if (langToggle) {
    langToggle.addEventListener("click", function (ev) {
      if (ev.metaKey || ev.ctrlKey || ev.shiftKey || ev.altKey || ev.button !== 0) {
        return;
      }
      var targetLang = langToggle.getAttribute("data-target-lang");
      if (targetLang === "en" || targetLang === "zh") {
        try {
          localStorage.setItem("blog-lang", targetLang);
        } catch (e) {}
      }
      var href = langToggle.getAttribute("href");
      if (href) {
        try {
          var targetUrl = new URL(href, window.location.origin);
          var keepHash = langToggle.getAttribute("data-preserve-hash") === "true";
          ev.preventDefault();
          window.location.href = targetUrl.pathname + window.location.search + (keepHash ? window.location.hash : "");
        } catch (e) {}
      }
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
    btn.textContent = i18n.copy;
    btn.setAttribute("aria-label", i18n.copyAria);
    var resetTimer = null;
    btn.addEventListener("click", function () {
      var code = pre.querySelector("code");
      var text = code ? code.innerText : pre.innerText;
      if (!navigator.clipboard || !navigator.clipboard.writeText) return;
      navigator.clipboard
        .writeText(text)
        .then(function () {
          btn.textContent = i18n.copied;
          btn.classList.add("is-copied");
          if (resetTimer) clearTimeout(resetTimer);
          resetTimer = setTimeout(function () {
            btn.textContent = i18n.copy;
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

  // 6. Native <dialog> click-to-zoom lightbox for article images
  var zoomImgs = document.querySelectorAll(".article-body .blog-frame img, .article-body > p > img");
  if (zoomImgs.length > 0 && typeof HTMLDialogElement !== "undefined") {
    var dialog = null;
    var lbImg = null;
    var lbCaption = null;
    var lbZoomBtn = null;
    var lbStage = null;
    var lastTrigger = null;

    var setZoomed = function (zoomed) {
      if (!dialog) return;
      dialog.classList.toggle("is-zoomed", zoomed);
      if (lbZoomBtn) {
        lbZoomBtn.textContent = zoomed ? i18n.fit : "1:1";
        lbZoomBtn.setAttribute("aria-pressed", zoomed ? "true" : "false");
      }
      if (zoomed && lbStage) {
        lbStage.scrollLeft = Math.max(0, (lbStage.scrollWidth - lbStage.clientWidth) / 2);
        lbStage.scrollTop = Math.max(0, (lbStage.scrollHeight - lbStage.clientHeight) / 2);
      }
    };

    var ensureLightbox = function () {
      if (dialog) return dialog;
      dialog = document.createElement("dialog");
      dialog.className = "img-lightbox";
      dialog.setAttribute("aria-label", i18n.imgPreview);
      dialog.innerHTML =
        '<div class="img-lightbox-inner">' +
        '  <div class="img-lightbox-bar">' +
        '    <button type="button" class="img-lightbox-btn" data-lb-zoom aria-pressed="false" title="' + i18n.toggleActualSize + '">1:1</button>' +
        '    <button type="button" class="img-lightbox-btn" data-lb-close aria-label="' + i18n.closePreview + '">&times;</button>' +
        "  </div>" +
        '  <div class="img-lightbox-stage"><img class="img-lightbox-img" alt=""></div>' +
        '  <p class="img-lightbox-caption"></p>' +
        "</div>";

      lbImg = dialog.querySelector(".img-lightbox-img");
      lbCaption = dialog.querySelector(".img-lightbox-caption");
      lbZoomBtn = dialog.querySelector("[data-lb-zoom]");
      lbStage = dialog.querySelector(".img-lightbox-stage");

      dialog.querySelector("[data-lb-close]").addEventListener("click", function () {
        dialog.close();
      });
      lbZoomBtn.addEventListener("click", function () {
        setZoomed(!dialog.classList.contains("is-zoomed"));
      });
      lbImg.addEventListener("click", function (ev) {
        ev.stopPropagation();
        setZoomed(!dialog.classList.contains("is-zoomed"));
      });
      lbStage.addEventListener("click", function (ev) {
        if (ev.target === lbStage) dialog.close();
      });
      dialog.addEventListener("close", function () {
        setZoomed(false);
        if (lastTrigger && typeof lastTrigger.focus === "function") {
          lastTrigger.focus();
        }
      });

      document.body.appendChild(dialog);
      return dialog;
    };

    var openLightbox = function (img) {
      lastTrigger = img;
      ensureLightbox();
      lbImg.src = img.currentSrc || img.src;
      lbImg.alt = img.alt || "";
      var fig = img.closest("figure");
      var capEl = fig ? fig.querySelector("figcaption") : null;
      lbCaption.textContent = (capEl && capEl.textContent.trim()) || img.alt || "";
      setZoomed(false);
      dialog.showModal();
    };

    zoomImgs.forEach(function (img) {
      if (img.closest("a")) return;
      img.classList.add("is-zoomable-img");
      img.setAttribute("tabindex", "0");
      img.setAttribute("role", "button");
      img.addEventListener("click", function () {
        openLightbox(img);
      });
      img.addEventListener("keydown", function (ev) {
        if (ev.key === "Enter" || ev.key === " ") {
          ev.preventDefault();
          openLightbox(img);
        }
      });
    });
  }

  // 7. Compact inline audio play buttons (.audio-pill)
  var audioBtns = document.querySelectorAll(".audio-pill[data-audio-src]");
  if (audioBtns.length > 0) {
    var activeAudio = null;
    var activeBtn = null;

    var resetAudioBtn = function (btn) {
      if (!btn) return;
      btn.classList.remove("is-playing");
      btn.setAttribute("aria-pressed", "false");
      var icon = btn.querySelector(".audio-pill-icon");
      if (icon) icon.textContent = "▶";
    };

    var stopActive = function () {
      if (activeAudio) {
        activeAudio.pause();
        activeAudio.currentTime = 0;
        activeAudio = null;
      }
      resetAudioBtn(activeBtn);
      activeBtn = null;
    };

    audioBtns.forEach(function (btn) {
      btn.setAttribute("aria-pressed", "false");
      btn.addEventListener("click", function () {
        var src = btn.getAttribute("data-audio-src");
        if (!src) return;
        if (activeBtn === btn) {
          stopActive();
          return;
        }
        stopActive();
        var audio = new Audio(src);
        activeAudio = audio;
        activeBtn = btn;
        btn.classList.add("is-playing");
        btn.setAttribute("aria-pressed", "true");
        var icon = btn.querySelector(".audio-pill-icon");
        if (icon) icon.textContent = "■";
        audio.addEventListener("ended", function () {
          if (activeBtn === btn) stopActive();
        });
        audio.addEventListener("error", function () {
          if (activeBtn === btn) stopActive();
        });
        audio.play().catch(function () {
          if (activeBtn === btn) stopActive();
        });
      });
    });
  }

  // 8. Before / After image compare sliders (`{{ <compare /> }}`)
  var compares = document.querySelectorAll("[data-compare]");
  compares.forEach(function (fig) {
    var range = fig.querySelector(".blog-compare-range");
    if (!range) return;
    var sync = function () {
      fig.style.setProperty("--compare-pos", range.value + "%");
    };
    range.addEventListener("input", sync);
    range.addEventListener("change", sync);
    sync();
  });
})();
