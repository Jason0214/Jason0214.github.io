// Opt-in runtime for interactive & animated blog posts (loaded when extra.interactive = true)
(function () {
  "use strict";

  function getTheme() {
    return document.documentElement.getAttribute("data-theme") || "light";
  }

  function prefersReducedMotion() {
    return !!(window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches);
  }

  function targetOrigin() {
    return window.location.origin && window.location.origin !== "null" ? window.location.origin : "*";
  }

  var iframes = Array.prototype.slice.call(document.querySelectorAll("iframe[data-anim-frame]"));
  var frameInView = new Map();

  function postToFrame(frame, payload) {
    try {
      if (frame.contentWindow) {
        frame.contentWindow.postMessage(payload, targetOrigin());
      }
    } catch (e) {}
  }

  function syncFrameVisibility(frame) {
    var inView = frameInView.has(frame) ? frameInView.get(frame) : true;
    postToFrame(frame, {
      type: "blog:visibility",
      visible: inView && document.visibilityState === "visible",
    });
  }

  // Sync theme + current visibility state whenever an iframe finishes loading
  iframes.forEach(function (frame) {
    frameInView.set(frame, false);
    frame.addEventListener("load", function () {
      postToFrame(frame, {
        type: "blog:theme",
        theme: getTheme(),
        reducedMotion: prefersReducedMotion(),
      });
      syncFrameVisibility(frame);
    });
  });

  window.addEventListener("blog:theme-change", function (ev) {
    var theme = (ev && ev.detail && ev.detail.theme) || getTheme();
    iframes.forEach(function (frame) {
      postToFrame(frame, {
        type: "blog:theme",
        theme: theme,
        reducedMotion: prefersReducedMotion(),
      });
    });
  });

  // Listen for auto-height resize messages from same-origin animation iframes
  window.addEventListener("message", function (ev) {
    if (window.location.origin !== "null" && ev.origin !== window.location.origin) return;
    var data = ev.data;
    if (!data || data.type !== "blog:anim-resize") return;
    var h = Number(data.height);
    if (!isFinite(h) || h < 120 || h > 2400) return;

    iframes.forEach(function (frame) {
      if (frame.contentWindow === ev.source) {
        frame.style.height = Math.ceil(h) + "px";
      }
    });
  });

  // Auto-pause animation iframes when scrolled out of viewport
  if (iframes.length > 0 && "IntersectionObserver" in window) {
    var io = new IntersectionObserver(
      function (entries) {
        entries.forEach(function (entry) {
          frameInView.set(entry.target, entry.isIntersecting);
          syncFrameVisibility(entry.target);
        });
      },
      { threshold: 0.08 }
    );
    iframes.forEach(function (frame) {
      io.observe(frame);
    });
  } else {
    iframes.forEach(function (frame) {
      frameInView.set(frame, true);
    });
  }

  // Pause/resume based on tab visibility while respecting each iframe's inView status
  document.addEventListener("visibilitychange", function () {
    var visible = document.visibilityState === "visible";
    iframes.forEach(function (frame) {
      syncFrameVisibility(frame);
    });
    window.dispatchEvent(new CustomEvent("blog:visibility-change", { detail: { visible: visible } }));
  });

  // Public helper API for inline colocated post scripts (extra.scripts)
  window.BlogInteractive = {
    getTheme: getTheme,
    prefersReducedMotion: prefersReducedMotion,
    onThemeChange: function (cb) {
      window.addEventListener("blog:theme-change", function (ev) {
        cb((ev && ev.detail && ev.detail.theme) || getTheme());
      });
    },
    observeVisibility: function (el, cb) {
      if (!el || typeof cb !== "function") return function () {};
      var inView = true;
      var notify = function () {
        cb(inView && document.visibilityState === "visible");
      };
      var observer = null;
      if ("IntersectionObserver" in window) {
        observer = new IntersectionObserver(
          function (entries) {
            entries.forEach(function (entry) {
              inView = entry.isIntersecting;
              notify();
            });
          },
          { threshold: 0.08 }
        );
        observer.observe(el);
      }
      var onVis = function () {
        notify();
      };
      document.addEventListener("visibilitychange", onVis);
      return function () {
        if (observer) observer.disconnect();
        document.removeEventListener("visibilitychange", onVis);
      };
    },
  };
})();
