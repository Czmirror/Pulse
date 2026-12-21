// Pulseの同意状態を管理し、本番で許可された場合だけGA4を初期化する。
(() => {
  const id = "G-C377GQZ0CQ";
  const key = "pulse_analytics_consent_v1";
  const disabled = "ga-disable-" + id;
  const production = location.origin === "https://czmirror.github.io" &&
    ["/Pulse/", "/Pulse/index.html"].includes(location.pathname);
  const dialog = document.getElementById("consent");
  const settings = document.getElementById("privacy");
  if (!dialog.showModal) return;

  let started = false;
  function readChoice() {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  }

  function startAnalytics() {
    if (started) return;
    started = true;
    window.dataLayer = window.dataLayer || [];
    function gtag() { window.dataLayer.push(arguments); }
    gtag("js", new Date());
    gtag("config", id, {
      page_location: "https://czmirror.github.io/Pulse/",
      page_referrer: "",
      page_title: "Pulse",
      send_page_view: true,
      allow_google_signals: false,
      allow_ad_personalization_signals: false,
      cookie_domain: "none",
      cookie_path: "/Pulse/",
      cookie_prefix: "pulse",
    });
    const script = document.createElement("script");
    script.async = true;
    script.referrerPolicy = "no-referrer";
    script.src = "https://www.googletagmanager.com/gtag/js?id=" + id;
    document.head.append(script);
  }

  function applyChoice(choice) {
    const allowed = choice === "granted";
    document.getElementById("consent-state").textContent = !production
      ? "プレビューでは計測しません。"
      : allowed ? "現在は同意しています。" : "現在は計測していません。";
    window[disabled] = !production || !allowed;
    if (!production) return;
    if (allowed) {
      startAnalytics();
    } else if (started || choice === "denied") {
      // 同じホストで公開している他のサイトのCookieは残す。
      for (const name of ["pulse_ga", "pulse_ga_" + id.slice(2)]) {
        document.cookie = name + "=; Max-Age=0; Path=/Pulse/; Secure";
      }
    }
  }

  function choose(choice) {
    dialog.close();
    if (!production) return;
    try {
      localStorage.setItem(key, choice);
    } catch {
      // 容量不足で拒否を保存できなくても、古い許可は可能な限り消す。
      if (choice === "denied") {
        try { localStorage.removeItem(key); } catch { /* 保存領域が無効 */ }
      }
    }
    applyChoice(choice);
  }

  settings.hidden = false;
  document.body.classList.add("with-settings");
  settings.addEventListener("click", () => dialog.showModal());
  document.getElementById("decline").addEventListener("click", () => choose("denied"));
  document.getElementById("accept").addEventListener("click", () => choose("granted"));
  window.addEventListener("storage", event => {
    if (event.key === key || event.key === null) applyChoice(readChoice());
  });
  const choice = readChoice();
  if (production && choice !== "granted" && choice !== "denied") dialog.showModal();
  applyChoice(choice);
})();
