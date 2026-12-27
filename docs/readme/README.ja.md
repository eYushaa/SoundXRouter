<div align="center">

![SoundX Router Banner](../../static/logo1.png)

**配信者・ゲーマー・クリエイター向けのスタジオ品質オーディオルーティング＆ミキシングツール。**

[![Version](https://img.shields.io/badge/Version-V1.0.5-blueviolet)](https://github.com/eYushaa/SoundXRouter/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-stable-orange.svg)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6.svg)](https://www.microsoft.com/windows)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](https://github.com/eYushaa/SoundXRouter)

**言語:**
[English](../../README.md) ·
[Türkçe](README.tr.md) ·
[العربية](README.ar.md) ·
[Русский](README.ru.md) ·
[简体中文](README.zh.md) ·
**日本語** ·
[עברית](README.he.md) ·
[Français](README.fr.md) ·
[Deutsch](README.de.md) ·
[Español](README.es.md)

</div>

---

## V1.0.5 更新内容 (Changelog)

- **Rust で書き直し：** SoundX Router は 135 MB から約 4 MB の単一ネイティブ実行ファイルになり、Python もローカル Web サーバーも不要です。
- **ネイティブ WASAPI エンジン：** MME / DirectSound / WDM-KS の選択に代わり低遅延ドライバーに一本化。サンプルレートは Windows が自動変換し、デバイスは Windows の ID で記憶します。
- **設定を引き継ぎ：** `config.json`、`presets.json`、`keybinds.json`、`sounds/` フォルダーはそのまま使えます。以前のドライバーとデバイスの選択は初回起動時に変換されます。

---

## V1.0.4 更新内容 (Changelog)

- **初回起動アニメーションガイド：** 初回起動時に Windows の表示言語に合わせて 6 ステップのガイドが自動表示されます（10言語対応）。ヘッダーの **`?`** ボタンからいつでも再表示でき、マイク入出力・ヘッドホンモニター・アプリミキサー・サウンドボードの使い方をわかりやすく解説します。
- **ガイド内のライブ設定＆即時テスト：** オーディオドライバー、入力マイク、マスター仮想出力、ヘッドホンモニターのオン/オフ・デバイス・音量をチュートリアル内からそのまま選択でき、フィードバックループ警告、**テスト音を送信**、**今すぐルーティングを試す**ボタンで即テストできます。
- **最終ステップの動的出力マイク案内：** 設定された出力マイク名をワンクリックコピー付きで強調表示し、ボイスレコーダー・Discord・OBS などの音声入力設定でその出力マイクを選択するよう分かりやすく案内します。
- **VB-Cable ワンクリック導入＆自動検出：** VB-Audio Virtual Cable が未導入の場合、公式インストーラーを自動ダウンロード＆起動し、完了をリアルタイムで検出してそのまま利用できます。
- **稼働中の設定リアルタイム反映＆描画修正：** ルーティング稼働中にドライバー、入出力デバイス、モニター出力、環境音、プリセットを変更すると再起動なしで即座に適用されるようになり、QtWebEngine Chromium 83 でのモーダル中央配置・オシロスコープ幅描画・フォーム余白も修正しました。

---

## V1.0.3 更新内容 (Changelog)

- **8種類のスタジオテーマ：** ヘッダーから即座に切り替えられる **Liquid Glass**、**Midnight Indigo**、**デイライトホワイト (Light)**、**Pure Black AMOLED**、**Cyberpunk Neon**、**エメラルドフォレスト**、**サンセット**、**Nordic Frost** を追加。ライト・AMOLED 向けの高コントラスト調整とテーマ連動オシロスコープ波形を搭載。
- **10言語ローカライズ＆OS言語の自動検出：** **English、Türkçe、العربية、Русский、简体中文、日本語、עברית、Français、Deutsch、Español** に完全対応。初回起動時に Windows の表示言語を自動判別し（未対応言語は英語で起動）、いつでも切り替えられます。
- **完全ベクター SVG アイコン化：** ナビゲーションタブ、アプリカード、ミュート操作、警告バナー、サウンドボードの絵文字をすべてテーマ対応の高精細 SVG アイコンに刷新。
- **文字体系別の最適フォント＆RTL対応：** ラテン文字・キリル文字・アラビア文字 (`Cairo`)・ヘブライ文字 (`Rubik`)・日本語 (`Noto Sans JP`) 向けに最適なフォントを設定。日本語以外の言語での可読性向上スケーリング、アラビア語・ヘブライ語向けの完全な右から左 (`RTL`) レイアウト、ドロップダウン内の括弧表示を整える BiDi 修正を実施。
- **ヘッダー中央固定＆描画品質向上：** 対称3カラムグリッド (`1fr auto 1fr`) によりルーティング開始時も中央タブのズレ（`0px`）を完全に解消。角丸ウィンドウの黒ずみアーティファクトを除去し、フッターの開始・停止ボタンを波形パネルと完全水平揃えにし、QtWebEngine Chromium 83 向けの `flex-gap` ポリフィルを搭載。

---

## スクリーンショット

> スクリーンショットは V1.0.3 英語版 UI の画面です。

| アプリ別オーディオミキサー | ルーティング＆デバイス設定 |
| :---: | :---: |
| ![Application Audio Mixer](../screenshots/app-mixer.png) | ![Routing and Devices](../screenshots/routing-devices.png) |

| サウンドボード | デイライトホワイト & Pure Black AMOLED テーマ |
| :---: | :---: |
| ![Soundboard](../screenshots/soundboard.png) | ![Daylight White Theme](../screenshots/theme-light.png) |

<div align="center">

![Pure Black AMOLED Theme](../screenshots/theme-amoled.png)

</div>

---

## SoundX Router とは？

**SoundX Router** は、あなた専用の Windows サウンド・アルケミースタジオです。味気ない素のマイク音声だけを届けるのはもう終わり。マイクから届くあなたの声に、BGM・ゲームの迫力ある効果音・ブラウザの音声・環境アンビエンス・サウンドボードのワンショットをリアルタイムで織り交ぜ、唯一無二の音響ブレンドとして Discord・OBS Studio・ゲーム・ボイスレコーダーへそのままルーティングできます。

### 主な機能

1. **リアルタイム複数アプリミキサー：** 複数アプリの音声を `0–150%` の個別フェーダー、ミュート、VU メーター付きでマイクストリームへ同時ミックス。
2. **仮想マイクブリッジ：** 最終ミックスを **SteelSeries Sonar - Microphone** や **VB-Audio Virtual Cable** などへ直接出力。
3. **ワンクリックコピー＆テストトーン：** 出力デバイス名をコピーしたり、テスト音を送信して Discord / OBS の入力レベルを即確認。
4. **フィードバックループ保護：** 入力と出力に同じ仮想ケーブルが選ばれた場合、自動で警告を表示してハウリングを防止。
5. **スマートヘッドホンモニター：** マイクへ音漏れ・ループを戻さず、実際のヘッドホンで配信音声をそのままモニタリング。
6. **ライブ VU メーター＆オシロスコープ：** **マイク入力**、**アプリミックス**、**マスター出力** をリアルタイムで可視化。
7. **プリセット＆状態自動保存：** 設定セットを `presets.json` に保存でき、アプリ構成・音量・テーマ・言語は `config.json` に自動保存。
8. **統合サウンドボード：** フルスクリーンゲーム中でもグローバルホットキー (`keybinds.json`) で `sounds/` 内の環境ループを再生。

---

## インストール

[Releases](https://github.com/eYushaa/SoundXRouter/releases) ページから `SoundXRouter-Setup.exe` をダウンロードして実行するだけで、SoundX Router を簡単にインストールできます。

---

## Discord / OBS 推奨設定

| SoundX Router の設定 | アプリ内の選択例 | Discord / OBS のマイク設定 |
| --- | --- | --- |
| **マイク / プライマリ入力** | USBマイク または `CABLE Output (VB-Audio Virtual Cable)` | — |
| **マスター仮想出力** | `SteelSeries Sonar - Microphone` または `CABLE Input` | 対応する入力デバイス（`CABLE Output` または `SteelSeries Sonar`）を選択 |
| **ヘッドホンモニター** | お使いの実機ヘッドホン / スピーカー | 出力デバイスに実際のヘッドホンを選択 |

---

## プロジェクト構成

```text
SoundXRouter/
├── src/main.rs             # フレームレス WebView2 ウィンドウ
├── src/api.rs              # ローカル UI API
├── src/manager.rs          # デバイス検出・ルーティング統合・プリセット管理
├── src/engine.rs           # WASAPI 低遅延ミキシングエンジン
├── src/app_mixer.rs        # プロセス別 WASAPI ループバック取得
├── src/devices.rs          # Windows レジストリ＆オーディオエンドポイント補助
├── src/hotkeys.rs          # サウンドボード用グローバルホットキー管理
├── Cargo.toml              # Rust 依存ライブラリ (cargo build --release)
├── templates/index.html    # スタジオ UI テンプレート
├── static/                 # モジュール CSS・テーマ・i18n・flex-gap ポリフィル・JS・logo.ico
└── docs/                   # 10言語の README およびスクリーンショット
```

---

<div align="center">

**Made with care by eYushaa**  
*Control your sound, own your stream.*

</div>
