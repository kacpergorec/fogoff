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
document.querySelector(".wall").addEventListener("click", () => demo.classList.add("clear"));
windows.forEach((win) => win.addEventListener("click", () => {
  demo.classList.remove("clear");
  windows.forEach((other) => other.classList.toggle("on", other === win));
}));

// The same steps as in the app. Its blur radius is for a full screen, so the small demo scales it down.
const settings = {
  dim: ["--dim", (v) => v / 100],
  blur: ["--blur", (v) => v * 0.7 + "px"],
  gray: ["--gray", (v) => v / 100],
  fade: ["--fade", (v) => v / 1000 + "s"],
};
Object.entries(settings).forEach(([name, [property, toCss]]) => {
  const radios = document.querySelectorAll(`input[name="${name}"]`);
  const apply = () => root.style.setProperty(property, toCss(Number(document.querySelector(`input[name="${name}"]:checked`).value)));
  radios.forEach((radio) => radio.addEventListener("change", apply));
  apply();
});
