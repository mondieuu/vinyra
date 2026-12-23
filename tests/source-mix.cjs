// Count first-party source bytes, including tests and build scripts.
const fs = require("node:fs");
const path = require("node:path");
const languages = {
  ".rs": "Rust",
  ".js": "JavaScript",
  ".cjs": "JavaScript",
  ".css": "CSS",
  ".html": "HTML",
  ".ps1": "PowerShell",
};
const counts = {};
function add(language, bytes) {
  counts[language] = (counts[language] || 0) + bytes;
}
for (const dir of ["src", "installer", "assets", "tests"]) {
  for (const file of fs.readdirSync(dir, { recursive: true })) {
    const lang = languages[path.extname(file)];
    if (!lang) continue;
    const data = fs.readFileSync(path.join(dir, file), "utf8");
    add(lang, Buffer.byteLength(data));
    if (lang === "HTML") {
      for (const [, tag, body] of data.matchAll(
        /<(style|script)\b[^>]*>([\s\S]*?)<\/\1>/gi,
      )) {
        const n = Buffer.byteLength(body);
        add(tag === "style" ? "CSS" : "JavaScript", n);
        add(lang, -n);
      }
    }
  }
}
const total = Object.values(counts).reduce((a, b) => a + b, 0);
for (const [name, size] of Object.entries(counts).sort((a, b) => b[1] - a[1])) {
  console.log(name, size, ((size * 100) / total).toFixed(1) + "%");
}
console.log("Total bytes", total);
