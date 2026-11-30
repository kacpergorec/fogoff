// Scroll reveal and the copy button as on the SideCal site, then the live demo.
const reveal = [...document.querySelectorAll('.reveal')];
if ('IntersectionObserver' in window && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
  const io = new IntersectionObserver((entries) => {
    for (const e of entries) if (e.isIntersecting) { e.target.classList.add('in'); io.unobserve(e.target); }
  }, { rootMargin: '0px 0px -8% 0px' });
  reveal.forEach((el) => io.observe(el));
} else {
  reveal.forEach((el) => el.classList.add('in'));
}

const UI = window.SC_UI || {};
document.querySelectorAll('.copy').forEach((b) => b.addEventListener('click', async () => {
  try { await navigator.clipboard.writeText(b.dataset.copy); b.textContent = UI.copied || 'Copied'; } catch { b.textContent = UI.manual || 'Press Cmd+C'; }
  setTimeout(() => (b.textContent = UI.copy || 'Copy'), 1600);
}));

const root = document.documentElement;
const windows = document.querySelectorAll(".win");
const demo = document.querySelector(".demo");
document.querySelector(".wall").addEventListener("click", () => {
  demo.classList.add("clear", "saw-desktop");
});
windows.forEach((win) => win.addEventListener("click", () => {
  demo.classList.remove("clear");
  demo.classList.add("saw-window");
  windows.forEach((other) => other.classList.toggle("on", other === win));
}));

// The same steps as in the app. Its blur radius is for a full screen, so the small demo scales it down.
const cssFor = {
  dim: ["--dim", (v) => v / 100],
  blur: ["--blur", (v) => v * 0.7 + "px"],
  gray: ["--gray", (v) => v / 100],
};
// After DOMContentLoaded, so the step names are already translated.
document.addEventListener("DOMContentLoaded", () => {
  Object.entries(cssFor).forEach(([id, [property, toCss]]) => {
    const input = document.getElementById(id);
    const values = input.dataset.values.split(",").map(Number);
    const names = input.parentElement.querySelectorAll(".steps span");
    const output = input.parentElement.querySelector("output");
    const apply = () => {
      const step = Number(input.value);
      root.style.setProperty(property, toCss(values[step]));
      input.style.setProperty("--p", (100 * step) / (values.length - 1) + "%");
      output.textContent = names[step].textContent;
      input.setAttribute("aria-valuetext", names[step].textContent);
    };
    input.addEventListener("input", apply);
    apply();
  });
});

const fades = document.querySelectorAll('input[name="fade"]');
const applyFade = () => root.style.setProperty("--fade", document.querySelector('input[name="fade"]:checked').value / 1000 + "s");
fades.forEach((radio) => radio.addEventListener("change", applyFade));
applyFade();

// The fog rolls in shortly after the page appears.
setTimeout(() => document.querySelector(".demo").classList.remove("intro"), 700);

// Scroll turns the hero's fogged desktop into the mockup: the headline card leaves, the desktop shrinks into place.
const morph = document.querySelector(".morph");
const stage = morph.querySelector(".stage");
const card = stage.querySelector(".front");
const caption = stage.querySelector(".caption");
const clamp = (v) => Math.min(1, Math.max(0, v));
const lerp = (a, b, t) => a + (b - a) * t;

function drive() {
  const width = stage.clientWidth;
  const height = stage.clientHeight;
  const travel = morph.offsetHeight - height;
  const raw = clamp((52 - morph.getBoundingClientRect().top) / (travel * 0.8));
  const t = raw * raw * (3 - 2 * raw);

  const startWidth = Math.min(1240, width - 20);
  const endWidth = Math.min(900, width - 32);
  const captionSpace = caption.offsetHeight + 32;
  const ratio = width <= 600 ? 4 / 3 : 10 / 16;
  const endHeight = Math.min(endWidth * ratio, height - captionSpace - 16);
  const frame = stage.querySelector(".demo").style;
  frame.width = lerp(startWidth, endWidth, t) + "px";
  frame.height = lerp(height - 20, endHeight, t) + "px";
  frame.top = lerp(8, captionSpace + (height - captionSpace - endHeight) / 2, t) + "px";

  // The card shrinks towards the editor window and is gone early, so the two never sit on top of each other for long.
  const cardOpacity = 1 - clamp((t - 0.12) / 0.3);
  card.style.setProperty("--front-opacity", cardOpacity);
  card.style.setProperty("--front-scale", 1 - 0.55 * clamp(t / 0.45));
  card.style.visibility = cardOpacity ? "visible" : "hidden";
  caption.style.setProperty("--caption-opacity", clamp((t - 0.6) / 0.4));
  const cue = stage.querySelector(".scroll-cue");
  const cueOpacity = 1 - clamp(raw / 0.12);
  cue.style.setProperty("--cue-opacity", cueOpacity);
  cue.style.visibility = cueOpacity ? "visible" : "hidden";
  stage.querySelector(".demo").classList.toggle("behind", t < 0.5);
}

// Short screens and reduced motion get the plain stacked layout.
if (innerHeight >= 600 && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
  morph.classList.add("live");
  let queued = false;
  const request = () => {
    if (queued) return;
    queued = true;
    requestAnimationFrame(() => { queued = false; drive(); });
  };
  addEventListener("scroll", request, { passive: true });
  addEventListener("resize", request);
  document.addEventListener("DOMContentLoaded", drive);
  addEventListener("load", drive);
  drive();
}
