/* Runs in <head> before the page draws: applies the visitor's saved palette and brightness, so
   the page never flashes the default first. Without a saved choice the default stays (P08, dark). */
(function () {
  "use strict";
  try {
    var root = document.documentElement;
    var palette = window.localStorage.getItem("oddly-palette");
    var mode = window.localStorage.getItem("oddly-mode");
    if (palette && /^P[0-9]{2}$/.test(palette)) {
      root.setAttribute("data-palette", palette);
    }
    if (mode === "dark" || mode === "light") {
      root.setAttribute("data-mode", mode);
    }
  } catch (e) {
    /* Storage blocked: keep the default. */
  }
})();
