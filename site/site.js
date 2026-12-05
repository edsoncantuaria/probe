const TEXT = {
  en: {},
  pt: {
    kicker: "[ cliente http nativo ]", h1: "A bancada de um pedido.",
    lead: "Cole um cURL, importe um arquivo Postman ou OpenAPI e aperte Enviar. Os segredos ficam no cofre do sistema. Quando o pedido está certo, exporte como teste.",
    send: "Enviar", sendNote: "Aperte: os anéis são o que o Probe mostra enquanto um pedido está em voo.",
    f1: "formatos de importação: cURL, Postman v2.1, OpenAPI 3.x", f2: "idiomas: English, Português, Español",
    f3: "testes automatizados, incluindo capturas da interface nos dois temas",
    r1t: "Segredos nunca tocam o arquivo", r1: "Marque uma variável como segredo e o valor vai para o cofre do sistema. O arquivo do workspace, o cURL copiado, as coleções e os cassetes de teste levam só {{nome}}.",
    r2t: "Webhooks que verificam", r2: "Assine e verifique Standard Webhooks (HMAC-SHA256) com tolerância de 300 s, para exercitar um receptor com um evento bom e um adulterado.",
    r3t: "Um pedido vira teste", r3: "Exporte o par como cassete: pedido, status, corpo e cabeçalhos, com os cabeçalhos sensíveis mascarados. Reproduza na sua suíte.",
    r4t: "Local por construção", r4: "A demonstração fala com um servidor de eco em 127.0.0.1. Sem conta, sem sincronização em nuvem e sem telemetria.",
    gt: "Compile", gn: "Rust 1.88+. Linux e Windows. O CI gera os binários a cada push."
  },
  es: {
    kicker: "[ cliente http nativo ]", h1: "El banco de trabajo de una petición.",
    lead: "Pega un cURL, importa un archivo Postman u OpenAPI y pulsa Enviar. Los secretos se quedan en el llavero del sistema. Cuando la petición es correcta, expórtala como prueba.",
    send: "Enviar", sendNote: "Púlsalo: los anillos son lo que Probe muestra mientras una petición está en vuelo.",
    f1: "formatos de importación: cURL, Postman v2.1, OpenAPI 3.x", f2: "idiomas: English, Português, Español",
    f3: "pruebas automatizadas, incluidas capturas de la interfaz en los dos temas",
    r1t: "Los secretos nunca tocan el archivo", r1: "Marca una variable como secreta y su valor va al llavero del sistema. El archivo del workspace, el cURL copiado, las colecciones y los casetes de prueba llevan solo {{nombre}}.",
    r2t: "Webhooks que verifican", r2: "Firma y verifica Standard Webhooks (HMAC-SHA256) con tolerancia de 300 s, para probar un receptor con un evento bueno y uno manipulado.",
    r3t: "Una petición se vuelve prueba", r3: "Exporta el par como casete: petición, estado, cuerpo y cabeceras, con las cabeceras sensibles enmascaradas. Reprodúcelo en tu suite.",
    r4t: "Local por construcción", r4: "La demostración habla con un servidor de eco en 127.0.0.1. Sin cuenta, sin sincronización en la nube y sin telemetría.",
    gt: "Compílalo", gn: "Rust 1.88+. Linux y Windows. El CI genera los binarios en cada push."
  }
};
const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
const original = {};
document.querySelectorAll("[data-i18n]").forEach((el) => { original[el.dataset.i18n] = el.textContent; });

function setLang(code) {
  document.documentElement.lang = code;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = (TEXT[code] && TEXT[code][el.dataset.i18n]) || original[el.dataset.i18n];
  });
  document.querySelectorAll(".langs button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.lang === code)));
}
document.querySelectorAll(".langs button").forEach((b) => b.addEventListener("click", () => setLang(b.dataset.lang)));

// Sonar: the same ring geometry the app draws; idle rings are static.
const canvas = document.getElementById("ping");
const ctx = canvas.getContext("2d");
let running = false;
function draw(phase, active) {
  const size = canvas.width, c = size / 2, max = c - 3;
  ctx.clearRect(0, 0, size, size);
  ctx.strokeStyle = ctx.fillStyle = "#0b2a63";
  ctx.beginPath(); ctx.arc(c, c, 5, 0, 7); ctx.fill();
  const rings = active
    ? [0, 1, 2].map((i) => { const t = (phase + i / 3) % 1; return [max * Math.max(t, 0.15), 1 - t]; })
    : [[max * 0.55, 0.9], [max, 0.5]];
  ctx.lineWidth = 3;
  rings.forEach(([r, a]) => { ctx.globalAlpha = a; ctx.beginPath(); ctx.arc(c, c, r, 0, 7); ctx.stroke(); });
  ctx.globalAlpha = 1;
}
draw(0, false);
document.getElementById("send").addEventListener("click", () => {
  if (running || reduced) return;
  running = true;
  const start = performance.now();
  (function frame(now) {
    const t = (now - start) / 1800;
    if (t >= 1) { running = false; draw(0, false); return; }
    draw((t * 2) % 1, true);
    requestAnimationFrame(frame);
  })(start);
});

// Counters count up once when the facts strip enters the viewport.
function count(el) {
  const target = Number(el.dataset.count);
  if (reduced) { el.textContent = target; return; }
  const start = performance.now();
  (function step(now) {
    const t = Math.min((now - start) / 900, 1);
    el.textContent = Math.round(target * (1 - Math.pow(1 - t, 3)));
    if (t < 1) requestAnimationFrame(step);
  })(start);
}
const seen = new IntersectionObserver((entries) => {
  entries.forEach((entry) => {
    if (!entry.isIntersecting) return;
    entry.target.classList.add("in");
    entry.target.querySelectorAll("[data-count]").forEach(count);
    seen.unobserve(entry.target);
  });
}, { threshold: 0.2 });
document.querySelectorAll(".reveal").forEach((el) => seen.observe(el));
window.__probeSite = { setLang };
