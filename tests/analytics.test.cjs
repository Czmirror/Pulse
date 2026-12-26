// 実際のGoogleタグを取得せずに本番判定と同意の遷移を検証する。
const { test } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const source = fs.readFileSync("web/analytics.js", "utf8");
const url = "https://czmirror.github.io/Pulse/";
const disabled = "ga-disable-G-C377GQZ0CQ";

function page(choice, address = url, blocked = false) {
  const scripts = [], cookies = [];
  const elements = {};
  const window = { addEventListener(type, handler) { this[type] = handler; } };
  const document = {
    body: { classList: { add() {} } },
    head: { append(script) { scripts.push(script); } },
    set cookie(value) { cookies.push(value); },
    createElement: () => ({}),
    getElementById(id) {
      return elements[id] ??= {
        addEventListener(type, handler) { this[type] = handler; },
        showModal() { this.open = true; },
        close() { this.open = false; },
      };
    },
  };
  const localStorage = {
    getItem() { if (blocked) throw Error(); return choice; },
    setItem(key, value) { if (blocked) throw Error(); choice = value; },
    removeItem() { choice = null; },
  };
  vm.runInNewContext(source, { window, document, location: new URL(address), localStorage });
  return { window, scripts, cookies, localStorage, ...elements };
}

test("未選択・不正値・拒否では送信せず、保存した拒否は再確認しない", () => {
  for (const choice of [null, "true", "denied"]) {
    const p = page(choice);
    assert.equal(Boolean(p.consent.open), choice !== "denied");
    p.decline.click();
    assert.equal(p.localStorage.getItem(), "denied");
    assert.equal(p.scripts.length, 0);
    assert.equal(p.window.dataLayer, undefined);
  }
});

test("同意後だけ固定URLで初期化し、撤回・再同意でも重複しない", () => {
  const p = page(null, url + "index.html?secret=test#fragment");
  assert.equal(p.scripts.length, 0);
  p.accept.click();
  assert.equal(p.localStorage.getItem(), "granted");
  assert.equal(p.window[disabled], false);
  assert.equal(p.scripts[0].src, "https://www.googletagmanager.com/gtag/js?id=G-C377GQZ0CQ");
  const [command, id, config] = p.window.dataLayer[1];
  assert.equal(command, "config");
  assert.equal(id, "G-C377GQZ0CQ");
  assert.equal(config.page_location, url);
  assert.equal(config.page_referrer, "");
  assert.equal(config.send_page_view, true);
  assert.equal(config.allow_google_signals, false);
  assert.equal(config.allow_ad_personalization_signals, false);
  p.privacy.click();
  p.decline.click();
  assert.equal(p.window[disabled], true);
  assert.equal(p.cookies.length, 2);
  p.privacy.click();
  p.accept.click();
  assert.equal(p.scripts.length, 1);
  assert.equal(p.window.dataLayer.length, 2);
});

test("保存済み同意と別タブからの取り消しを反映する", () => {
  const p = page("granted");
  assert.equal(p.scripts.length, 1);
  p.localStorage.removeItem();
  p.window.storage({ key: null });
  assert.equal(p.window[disabled], true);
});

test("本番以外は同意してもタグを取得しない", () => {
  for (const address of ["http://localhost/Pulse/", url + "preview/", url.replace("https:", "http:"), url.replace("czmirror", "other")]) {
    const p = page("granted", address);
    p.decline.click();
    assert.equal(p.localStorage.getItem(), "granted");
    p.localStorage.removeItem();
    p.accept.click();
    assert.equal(p.localStorage.getItem(), null);
    assert.equal(p.scripts.length, 0);
  }
});

test("保存領域が無効な場合は未選択で始まり、タグが応答しなくても拒否できる", () => {
  const p = page("granted", url, true);
  assert.equal(p.scripts.length, 0);
  p.accept.click();
  assert.equal(p.consent.open, false);
  p.privacy.click();
  p.decline.click();
  assert.equal(p.window[disabled], true);
});

test("ゲーム起動は同意処理の読み込みを待たず、HTMLから直接Googleに接続しない", () => {
  const html = fs.readFileSync("web/index.html", "utf8");
  assert.match(html, /<script async src="\.\/analytics\.js"><\/script>/);
  assert.doesNotMatch(html, /googletagmanager|google-analytics/);
  for (const id of ["consent", "consent-state", "privacy", "accept", "decline"]) {
    assert.ok(html.includes('id="' + id + '"'));
  }
});
