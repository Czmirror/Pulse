# Pulse

ブラウザで動くシンプルなリズムゲーム。
Bevy 0.15 + WebAssembly 製。PC・スマートフォン両対応。

## ゲームルール

- 画面中央の**ターゲットリング**に向かって外側から**パルス（円形の波）**が迫ってくる
- パルスがターゲットリングと重なった瞬間に**タップ / クリック**する
- 精度に応じてスコアが加算される：
  - **PERFECT** : +100 × コンボ倍率
  - **GOOD**    : +50 × コンボ倍率
  - **MISS**    : コンボリセット
- コンボが続くと倍率アップ（最大 ×4）
- 30 秒間のスコアを競う

## ビルド方法

```bash
# 依存ツールを含めて一括ビルド
./build_web.sh

# ローカルサーバで動作確認
python3 -m http.server 8080 --directory web
# ブラウザで http://localhost:8080 を開く
```

### 必要なもの

- Rust (stable, 1.85+)
- `wasm32-unknown-unknown` target（スクリプトが自動インストール）
- `wasm-bindgen-cli`（スクリプトが自動インストール）

> **ネイティブ Linux ビルドについて**
> `bevy_audio` は Linux では ALSA を使用するため、ネイティブビルド時は
> `libasound2-dev` が必要です。
> ```bash
> sudo apt-get install libasound2-dev
> ```
> ブラウザ向け WASM ビルド（`./build_web.sh`）および GitHub Actions CI は
> WASM ターゲットのみでビルドするため ALSA は不要です。

## 技術スタック

| ツール | バージョン |
|---|---|
| Bevy | 0.15 |
| wasm-bindgen | 0.2 |
| Rust edition | 2021 |

## フォント

画面表示に Inter Regular を使用しています。配布元は cosmic-text 0.12.1 に同梱された Inter で、ライセンスは [SIL Open Font License 1.1](assets/fonts/Inter-LICENSE) です。

## アクセス解析

本番の `https://czmirror.github.io/Pulse/` とその `index.html` でのみ、同意後に Google アナリティクスを読み込みます。拒否または未選択でもプレイできます。選択はブラウザに保存し、画面下の「アクセス解析の設定」で変更できます。保存できない場合はそのページでのみ選択を適用します。

GA4 の Pulse Web では拡張計測をオフにします。表示回数と総ユーザー数は同意した訪問に限られ、ユーザー数はブラウザ単位の目安です。GA4 の標準のセッションなどは含まれます。タップや得点のイベントは追加しません。撤回後は送信を停止し、過去の集計は残ります。

## 起動処理とアクセス解析の検証

Node.js 22以上で、起動処理と同意によるタグの読み込み制御を検証します。

    node --experimental-vm-modules --test tests/*.test.cjs

ブラウザAPIとゲーム初期化をテスト用に置き換え、読み込み失敗時の案内と再読み込みを確認します。画面の描画とタッチ操作は別途確認が必要です。

本番反映後は新しいブラウザ環境で、未選択・拒否時に Google タグへの通信がなく、同意後にページビューが1回だけ発生することを確認します。GA4 のリアルタイムでも受信を確認し、撤回して再読み込みした後に通信が止まることを確認します。
