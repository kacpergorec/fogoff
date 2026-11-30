const root = document.documentElement;

document.querySelector(".theme-toggle").addEventListener("click", () => {
  const theme = root.dataset.theme === "dark" ? "light" : "dark";
  root.dataset.theme = theme;
  try { localStorage.setItem("theme", theme); } catch (e) {}
});

const windows = document.querySelectorAll(".win");
windows.forEach((win) => win.addEventListener("click", () => {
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
