/* Oddly Software website behaviour. Loaded with defer; the pages work without it.

   The hero sting: the still image shows first. When motion is allowed and the browser can play
   transparent WebM, the video loads, replaces the still and plays once, muted. Safari cannot
   play transparent WebM, so it keeps the still. */
(function () {
  "use strict";

  function playSting() {
    var video = document.querySelector(".home-sting__video");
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
    function restore() {
      window.clearTimeout(fallback);
      media.classList.remove("home-sting--playing");
      video.hidden = true;
    }
    video.addEventListener("canplaythrough", function start() {
      video.removeEventListener("canplaythrough", start);
      video.hidden = false;
      var played = video.play();
      if (played && played.then) {
        played.then(function () {
          media.classList.add("home-sting--playing");
        }, restore);
      } else {
        media.classList.add("home-sting--playing");
      }
      /* Never leave the hero blank: give the still back if playback stalls. */
      fallback = window.setTimeout(restore, (video.duration || 10) * 1000 + 3000);
    });
    /* The still is the sting's last frame, so it takes over seamlessly at the end. */
    video.addEventListener("ended", restore);
    video.addEventListener("error", restore);
    video.preload = "auto";
    video.load();
  }

  playSting();
})();
