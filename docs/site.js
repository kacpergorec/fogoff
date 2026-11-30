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

const sliders = {
  dim: (v) => ["--dim", v / 100, v + "%"],
  blur: (v) => ["--blur", v + "px", v + " px"],
  gray: (v) => ["--gray", v / 100, v + "%"],
};
Object.entries(sliders).forEach(([id, read]) => {
  const input = document.getElementById(id);
  const output = document.querySelector(`output[for="${id}"]`);
  const apply = () => {
    const [name, value, label] = read(Number(input.value));
    root.style.setProperty(name, value);
    input.style.setProperty("--p", (100 * (input.value - input.min)) / (input.max - input.min) + "%");
    output.textContent = label;
  };
  input.addEventListener("input", apply);
  apply();
});

const fades = document.querySelectorAll('input[name="fade"]');
const applyFade = () => {
  const checked = document.querySelector('input[name="fade"]:checked');
  root.style.setProperty("--fade", checked.value / 1000 + "s");
};
fades.forEach((radio) => radio.addEventListener("change", applyFade));
applyFade();
