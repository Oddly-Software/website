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
