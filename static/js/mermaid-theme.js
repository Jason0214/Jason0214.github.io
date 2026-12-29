// Shared Mermaid theme configuration used by both the web renderer (mermaid-init.js)
// and the headless WeChat exporter (tools/wechat-export).
(function (root) {
  "use strict";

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

  root.BlogMermaidTheme = {
    FONT_STACK: FONT_STACK,
    getThemeConfig: getThemeConfig,
  };
})(typeof window !== "undefined" ? window : globalThis);
