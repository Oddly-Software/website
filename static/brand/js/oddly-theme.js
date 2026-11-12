/* Oddly Software theme switch. Load it with a plain script tag in <head>, without defer, so a
   saved theme applies before the first paint.
   Buttons with data-oddly-theme="system", "dark" or "light" set the theme; the choice is kept in
   localStorage under "oddly-theme" and each button's aria-pressed shows the current one. */
(function () {
  "use strict";
  var KEY = "oddly-theme";
  var MODES = ["system", "dark", "light"];
  var root = document.documentElement;

  function saved() {
    try {
      var mode = window.localStorage.getItem(KEY);
      return MODES.indexOf(mode) >= 0 ? mode : "system";
    } catch (e) {
      return "system";
    }
  }

  function apply(mode) {
    if (mode === "system") {
      root.removeAttribute("data-theme");
    } else {
      root.setAttribute("data-theme", mode);
    }
    var buttons = document.querySelectorAll("[data-oddly-theme]");
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute("aria-pressed", String(buttons[i].getAttribute("data-oddly-theme") === mode));
    }
  }

  function choose(mode) {
    try {
      window.localStorage.setItem(KEY, mode);
    } catch (e) {
      /* Storage blocked: the choice lasts for this page only. */
    }
    apply(mode);
  }

  apply(saved());
  document.addEventListener("click", function (event) {
    var button = event.target.closest ? event.target.closest("[data-oddly-theme]") : null;
    if (button) {
      choose(button.getAttribute("data-oddly-theme"));
    }
  });
  document.addEventListener("DOMContentLoaded", function () {
    apply(saved());
  });
})();
