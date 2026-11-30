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
