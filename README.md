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

## モード

タイトルで **CLASSIC** / **RHYTHM** を選び、START、SpaceまたはEnterで開始します。キーボードでは1 / 左矢印でCLASSIC、2 / 右矢印でRHYTHMを選択できます。

- **CLASSIC**: 従来どおり一定間隔で現れるパルスに合わせます。
- **RHYTHM**: 毎回同じ44音の譜面に挑戦します。STEADY（一定の拍）、DOUBLES（連打と休符）、FINALE（密度が上がる終盤）の順で進みます。BGMの再生はなく、目でリングを追い、既存の効果音を頼りに入力します。

両モードとも30秒で、判定・得点・コンボ倍率は共通です。リトライすると同じモードの先頭から再開します。結果のCHANGE MODEまたはEscapeでタイトルへ戻れます。ハイスコアはモード別で、ページを開いている間だけ保持します。Xへの共有文にもモード名が入ります。

### 受け入れ条件

- AC1: タイトルでモードを選べる。選択と音量変更だけではゲームが始まらない。
- AC2: RHYTHMは同じ44音で3段階に展開し、全音が判定猶予を含め30秒以内に収まる。CLASSICは従来の間隔を保つ。
- AC3: 再試行でモードと最高点を保持し、譜面と得点をリセットする。モード変更で別モードの最高点と混ざらない。
- AC4: 狭い画面でもモード選択・結果操作を行える。補助ラベルは16px、ボタンは高さ48px以上を基準とする。

譜面の0.4秒刻みと密度は仮調整値です。試験結果は[機能試験](docs/tests/functional/rhythm-mode.md)と[単体試験](docs/tests/unit/rhythm.md)に記録します。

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

## 起動処理の検証

Node.js 22以上で、配信HTML内の起動処理を検証します。

    node --experimental-vm-modules --test tests/startup.test.cjs

ブラウザAPIとゲーム初期化をテスト用に置き換え、読み込み失敗時の案内と再読み込みを確認します。画面の描画とタッチ操作は別途確認が必要です。

## 固定譜面の検証

Bevyを起動せず、本番で使う譜面モジュールの時刻境界・重複・リトライを検証できます。

```sh
rustc --edition 2021 --test src/rhythm.rs -o /tmp/pulse-rhythm-tests
/tmp/pulse-rhythm-tests
```

`src/rhythm.rs`がモードと固定譜面、`src/main.rs`が画面・判定との接続を担当します。
