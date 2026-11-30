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

const settings = {
  dim: (v) => ["--dim", v / 100],
  blur: (v) => ["--blur", v + "px"],
  gray: (v) => ["--gray", v / 100],
  fade: (v) => ["--fade", v / 1000 + "s"],
};
Object.entries(settings).forEach(([id, toCss]) => {
  const input = document.getElementById(id);
  const apply = () => root.style.setProperty(...toCss(Number(input.value)));
  input.addEventListener("input", apply);
  apply();
});
