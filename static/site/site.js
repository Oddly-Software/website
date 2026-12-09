/* Oddly Software website behaviour. Loaded with defer; the pages work without it.

   The hero sting: the still image shows first. When motion is allowed and the browser can play
   transparent WebM, the sting loads, replaces the still and plays once, muted. When it ends, the
   idle loop takes over: the sun keeps turning, the water keeps running and the swan keeps
   bobbing. The loop pauses while the hero is off screen or the tab is hidden. Safari cannot play
   transparent WebM, so it keeps the still. Any failure gives the still back. */
(function () {
  "use strict";

  function playSting() {
    var video = document.querySelector(".home-sting__video");
    var idle = document.querySelector(".home-sting__idle");
    if (!video || !video.parentElement) {
      return;
    }
    var media = video.parentElement;
    if (window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      return;
    }
    var isApple = /Apple/.test(navigator.vendor || "");
    if (isApple || !video.canPlayType || !video.canPlayType('video/webm; codecs="vp9"')) {
      return;
    }
    var fallback = null;
    var idleOn = false;
    var onScreen = true;

    function showStill() {
      window.clearTimeout(fallback);
      media.classList.remove("home-sting--playing", "home-sting--idle");
      video.hidden = true;
      if (idle) {
        idle.pause();
        idle.hidden = true;
      }
      idleOn = false;
    }

    function idleReady() {
      return idle && idle.readyState >= 3; /* HAVE_FUTURE_DATA */
    }

    function shouldRun() {
      return onScreen && !document.hidden;
    }

    function startIdle() {
      if (!idleReady() || idleOn) {
        return;
      }
      idleOn = true;
      idle.hidden = false;
      var played = shouldRun() ? idle.play() : null;
      media.classList.add("home-sting--idle");
      media.classList.remove("home-sting--playing");
      video.hidden = true;
      if (played && played.catch) {
        played.catch(showStill);
      }
    }

    function stingEnded() {
      window.clearTimeout(fallback);
      if (idleReady()) {
        startIdle();
      } else {
        /* The still is the sting's last moment; the loop joins it once it has loaded. */
        showStill();
        if (idle) {
          idle.addEventListener("canplaythrough", startIdle, { once: true });
        }
      }
    }

    function loadIdle() {
      if (!idle) {
        return;
      }
      idle.addEventListener("error", showStill);
      idle.preload = "auto";
      idle.load();
    }

    function updateIdle() {
      if (!idleOn) {
        return;
      }
      if (shouldRun()) {
        var played = idle.play();
        if (played && played.catch) {
          played.catch(showStill);
        }
      } else {
        idle.pause();
      }
    }

    video.addEventListener("canplaythrough", function start() {
      video.removeEventListener("canplaythrough", start);
      video.hidden = false;
      var played = video.play();
      if (played && played.then) {
        played.then(function () {
          media.classList.add("home-sting--playing");
          loadIdle();
        }, showStill);
      } else {
        media.classList.add("home-sting--playing");
        loadIdle();
      }
      /* Never leave the hero blank: give the still back if playback stalls. */
      fallback = window.setTimeout(stingEnded, (video.duration || 10) * 1000 + 3000);
    });
    video.addEventListener("ended", stingEnded);
    video.addEventListener("error", showStill);

    document.addEventListener("visibilitychange", updateIdle);
    if ("IntersectionObserver" in window) {
      new IntersectionObserver(function (entries) {
        onScreen = entries[entries.length - 1].isIntersecting;
        updateIdle();
      }).observe(media);
    }

    video.preload = "auto";
    video.load();
  }

  playSting();
})();

/* The palette switch in the footer: the owner's shortlist (palettes.js), dark or light. The choice
   is kept in localStorage and applied before drawing by palette-init.js. Hidden without script. */
(function () {
  "use strict";

  var box = document.getElementById("palette-switch");
  var select = document.getElementById("palette-select");
  var list = window.ODDLY_PALETTES;
  if (!box || !select || !list) {
    return;
  }
  var root = document.documentElement;
  var buttons = box.querySelectorAll("[data-mode-choice]");

  function save(key, value) {
    try {
      window.localStorage.setItem(key, value);
    } catch (e) {
      /* Storage blocked: the choice lasts for this page only. */
    }
  }

  function show() {
    select.value = root.getAttribute("data-palette");
    for (var i = 0; i < buttons.length; i++) {
      var on = buttons[i].getAttribute("data-mode-choice") === root.getAttribute("data-mode");
      buttons[i].setAttribute("aria-pressed", on ? "true" : "false");
    }
  }

  for (var i = 0; i < list.length; i++) {
    var option = document.createElement("option");
    option.value = list[i].id;
    option.textContent = list[i].id + " " + list[i].name;
    select.appendChild(option);
  }
  if (!list.some(function (p) { return p.id === root.getAttribute("data-palette"); })) {
    root.setAttribute("data-palette", window.ODDLY_DEFAULT_PALETTE);
  }
  select.addEventListener("change", function () {
    root.setAttribute("data-palette", select.value);
    save("oddly-palette", select.value);
  });
  for (var j = 0; j < buttons.length; j++) {
    buttons[j].addEventListener("click", function (event) {
      var mode = event.currentTarget.getAttribute("data-mode-choice");
      root.setAttribute("data-mode", mode);
      save("oddly-mode", mode);
      show();
    });
  }
  show();
  box.hidden = false;
})();

/* Dev log search. The search page loads /search-index.json and looks for the typed words in the
   visitor's own browser, so the published site needs no server. Every word must match, each as
   the start of a word; titles rank above summaries, tags and body text. Results are built with
   textContent only, so nothing typed or indexed is ever read as HTML. */
(function () {
  "use strict";

  var results = document.getElementById("search-results");
  var status = document.getElementById("search-status");
  var input = document.getElementById("search-q");
  if (!results || !status || !input) {
    return;
  }

  var MAX_RESULTS = 30;
  var MAX_WORDS = 8;
  var index = null;

  function words(text) {
    return (text.toLowerCase().match(/[\p{L}\p{N}]+/gu) || []);
  }

  function score(entry, terms) {
    var total = 0;
    for (var i = 0; i < terms.length; i++) {
      var best = 0;
      var fields = [[entry.titleWords, 10], [entry.summaryWords, 5], [entry.tagWords, 3], [entry.textWords, 1]];
      for (var f = 0; f < fields.length; f++) {
        for (var w = 0; w < fields[f][0].length; w++) {
          if (fields[f][0][w].indexOf(terms[i]) === 0) {
            best = Math.max(best, fields[f][1]);
            break;
          }
        }
      }
      if (best === 0) {
        return 0;
      }
      total += best;
    }
    return total;
  }

  /* A short piece of the body around the first match, or the summary when the body has none. */
  function snippet(entry, terms) {
    var lower = entry.text.toLowerCase();
    var at = -1;
    for (var i = 0; i < terms.length && at < 0; i++) {
      at = lower.indexOf(terms[i]);
    }
    if (at < 0) {
      return entry.summary;
    }
    var start = Math.max(0, at - 60);
    var piece = entry.text.slice(start, start + 160).trim();
    return (start > 0 ? "... " : "") + piece + (start + 160 < entry.text.length ? " ..." : "");
  }

  function show(entry, terms) {
    var li = document.createElement("li");
    li.className = "pan cut post post-entry";
    var inner = document.createElement("div");
    inner.className = "in";
    var time = document.createElement("time");
    time.className = "when";
    time.setAttribute("datetime", entry.iso);
    time.textContent = entry.iso;
    var body = document.createElement("div");
    body.className = "post-entry__body";
    var title = document.createElement("h2");
    title.className = "oddly-entry__title";
    var link = document.createElement("a");
    link.setAttribute("href", entry.url);
    link.textContent = entry.title;
    title.appendChild(link);
    var summary = document.createElement("p");
    summary.className = "summary";
    summary.textContent = snippet(entry, terms);
    body.appendChild(title);
    body.appendChild(summary);
    inner.appendChild(time);
    inner.appendChild(body);
    li.appendChild(inner);
    return li;
  }

  function run() {
    var query = input.value.trim().slice(0, 200);
    var terms = words(query).slice(0, MAX_WORDS);
    results.textContent = "";
    if (terms.length === 0) {
      results.hidden = true;
      status.textContent = "Search finds words in dev log titles, summaries, tags and text.";
      return;
    }
    var found = [];
    for (var i = 0; i < index.length; i++) {
      var s = score(index[i], terms);
      if (s > 0) {
        found.push({ entry: index[i], score: s });
      }
    }
    found.sort(function (a, b) {
      return b.score - a.score || (a.entry.iso < b.entry.iso ? 1 : -1);
    });
    found = found.slice(0, MAX_RESULTS);
    for (var j = 0; j < found.length; j++) {
      results.appendChild(show(found[j].entry, terms));
    }
    results.hidden = found.length === 0;
    status.textContent = "";
    if (found.length === 0) {
      status.appendChild(document.createTextNode("No posts match "));
    } else {
      status.appendChild(document.createTextNode(found.length + (found.length === 1 ? " post matches " : " posts match ")));
    }
    var strong = document.createElement("strong");
    strong.textContent = query;
    status.appendChild(strong);
    status.appendChild(document.createTextNode("."));
    document.title = "Search: " + query + " - Oddly Software";
  }

  function start() {
    var q = new URLSearchParams(window.location.search).get("q");
    if (q) {
      input.value = q;
    }
    run();
    input.addEventListener("input", run);
    var form = input.form;
    if (form) {
      form.addEventListener("submit", function (event) {
        event.preventDefault();
        if (window.history && window.history.replaceState) {
          var q2 = input.value.trim();
          window.history.replaceState(null, "", q2 ? "?q=" + encodeURIComponent(q2) : window.location.pathname);
        }
        run();
      });
    }
  }

  fetch(results.getAttribute("data-index"), { credentials: "same-origin" })
    .then(function (response) {
      if (!response.ok) {
        throw new Error("search index " + response.status);
      }
      return response.json();
    })
    .then(function (data) {
      index = data.map(function (entry) {
        entry.titleWords = words(entry.title);
        entry.summaryWords = words(entry.summary);
        entry.tagWords = words(entry.tags);
        entry.textWords = words(entry.text);
        return entry;
      });
      start();
    })
    .catch(function () {
      status.textContent = "Search is not available right now. The dev log lists every post.";
    });
})();

(function () {
  "use strict";

  /* Benchmarks: answers and thinking load when their fold-out opens (some are hundreds of
     kilobytes), shown as plain text and never run. The results cards sort and filter. */
  function benchmarkTexts() {
    var boxes = document.querySelectorAll("details.bm-text[data-src]");
    Array.prototype.forEach.call(boxes, function (box) {
      box.addEventListener("toggle", function () {
        if (!box.open || box.getAttribute("data-loaded")) {
          return;
        }
        box.setAttribute("data-loaded", "1");
        var pre = document.createElement("pre");
        var code = document.createElement("code");
        code.textContent = "Loading...";
        pre.appendChild(code);
        box.appendChild(pre);
        fetch(box.getAttribute("data-src")).then(function (r) {
          if (!r.ok) {
            throw new Error(r.status);
          }
          return r.text();
        }).then(function (text) {
          code.textContent = text;
        }).catch(function () {
          code.textContent = "Could not load this text; use the plain text link above.";
          box.removeAttribute("data-loaded");
        });
      });
    });
  }

  function benchmarkCards() {
    var tools = document.querySelector("[data-bm-tools]");
    var list = document.querySelector("[data-bm-cards]");
    if (!tools || !list) {
      return;
    }
    tools.hidden = false;
    var sortKey = "answer";
    var show = "all";
    function apply() {
      var items = Array.prototype.slice.call(list.children);
      items.sort(function (a, b) {
        return parseFloat(b.getAttribute("data-" + sortKey)) - parseFloat(a.getAttribute("data-" + sortKey));
      });
      items.forEach(function (li) {
        li.hidden = show !== "all" && li.getAttribute("data-result") !== show;
        list.appendChild(li);
      });
      Array.prototype.forEach.call(tools.querySelectorAll("button"), function (b) {
        var on = b.getAttribute("data-sort") === sortKey || b.getAttribute("data-show") === show;
        b.setAttribute("aria-pressed", on ? "true" : "false");
      });
    }
    tools.addEventListener("click", function (e) {
      var b = e.target.closest("button");
      if (!b) {
        return;
      }
      if (b.hasAttribute("data-sort")) {
        sortKey = b.getAttribute("data-sort");
      } else if (b.hasAttribute("data-show")) {
        show = b.getAttribute("data-show");
      }
      apply();
    });
  }

  benchmarkTexts();
  benchmarkCards();
})();
