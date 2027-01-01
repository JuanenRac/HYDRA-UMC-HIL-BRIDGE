<!-- =============================================================================
HYDRA-UMC-HIL-BRIDGE - Hardware-in-the-loop bridge
Copyright (C) JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/HYDRA_UMC_BANNER.svg" alt="HYDRA-UMC-HIL-BRIDGE banner" width="100%">
</p>

# 🔁 HYDRA-UMC-HIL-BRIDGE

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 简体中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### ⚡ 実際と仮想の同期のためのハードウェア・イン・ザ・ループインターフェース

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Rust-2021-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Safety-Interlock-gated-red.svg" alt="Safety">
  <img src="https://img.shields.io/badge/Tests-299%20passing-2ea44f.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-0F6CBD.svg" alt="Maturity">
</p>

---

> **安全性とセキュリティの現状:** このエコシステムは認証された安全システムではありません。ハードウェアの E-STOP 経路、ファームウェアが強制する制限やインターロックはまだありません。動作コマンドで実機が動いたのは 3D プリンターとピックアンドプレース機だけで(CNC やレーザーは未実施)、ここでの停止はいずれも安全機能ではありません。ファームウェアイメージは CRC-32 と Ed25519 署名で検査し、リリースビルドは公開済みの開発用鍵を拒否します(リレーの先の URTC のブートローダーは共有鍵を使わなくなりました。メイン基板が公開鍵の表に対して Ed25519 のレコードを検証し、拡張ボードはメイン基板がそのイメージ自体を確認した場合にだけイメージをインストールします)。TLS と相互 TLS は任意で、既定では無効です。独自基板はまだ実装も試験もされていません。ここに書かれた内容を人の安全のために頼る前に、[セキュリティベースライン](https://github.com/JuanenRac/HYDRA-UMC-DOCS/blob/main/docs/SECURITY_BASELINE.md)と[脅威モデル](https://github.com/JuanenRac/HYDRA-UMC-DOCS/blob/main/docs/THREAT_MODEL.md)をお読みください。

---

## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.2.1` |
| 成熟度 | 機能する |
| テスト | 299 (`cargo test`) |
| 技術 | Rust / hardware-in-the-loop I/O |
| 対象 | HYDRA-UMC セルの Raspberry Pi CM5 |
| 実機での確認 | シミュレーションのみ：エミュレーター、模擬部品、シミュレーターで試験済み。このバージョンについて実機での動作記録はありません |

**移動：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [機能](#-機能) · [セキュリティと安全](#-セキュリティと安全) · [インターフェース](#-インターフェース) · [設定](#-設定) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [トラブルシューティング](#-トラブルシューティング) · [リポジトリの構成](#-リポジトリの構成) · [関連プロジェクト](#-関連プロジェクト)

## 🚦 プロジェクトの状況

各行はこのリポジトリの一部分で、信号は今日どこまで進んでいるかを示します。計画ではなく、リポジトリが示せるもの（テスト、ビルド、実行）に基づいて書かれています。

🟢 完了・検証済み · 🟡 動作する（既知の制限あり） · 🟠 一部のみ、または未検証 · 🔴 未実装または動作しない

| 領域 | 状態 | ここでの意味 |
|---|---|---|
| ソフトウェア | 🟡 | 主な目的では動作します。足りない点はこの README の正直さの確認に書かれています |
| テスト | 🟢 | 自動テスト 299 件。変更のたびに実行されます |
| 実機 | 🟠 | シミュレーションのみ：エミュレーター、模擬部品、シミュレーターで試験済み。このバージョンについて実機での動作記録はありません |
| 連携 | 🟠 | メッセージとルートは SDK の共通契約に照らして検証されていますが、実機と一緒に動かしたことはありません |
| セキュリティ | 🟠 | 一部の保護（トークン、受け付ける内容の制限）はありますが、すべてがテストで網羅されているわけではなく、プロジェクト外のレビューもありません |
| デプロイ | 🟡 | CM5 のテストベンチにインストーラーとユニット付きのサービスとして導入され、更新のたびに再起動されます |
| 運用 | 🟡 | Prometheus テキスト形式の /metrics と健全性の概要を公開しますが、監視ダッシュボードにはまだ接続していません |
| アップデート | 🟡 | HYDRA-UMC-UPDATER で更新します（署名付きトレイン、バックアップ、ロールバックはコンピューター上で試験済み） |
| 停止と安全 | 🔴 | 停止コマンドはありますが、機器や状態の取得元にはまだ何も接続されていません。停止はシステムの別の部分から行う必要があります |
| ドキュメント | 🟢 | 8 言語の README。変更のたびにマニフェストと照合されます |

## 🎯 概要

**HYDRA-UMC-HIL-BRIDGE** は、ハードウェア・イン・ザ・ループ(HIL)機能を実現するための通信の幹線を目指しています。物理コントローラーとデジタルツインエンジンの間でコマンドをルーティングして状態をミラーリングしますが、実際のコントローラーはまだ接続されていません。

開発者は、任意のインターフェース（アプリ、Suite、Studio）からコマンドを
シミュレーターへ送信でき、それはあたかも物理的なロボットであるかのよう
に扱われます。逆に、物理ロボットの動きを仮想世界へミラーリングし、
リモート監視やデジタルツインシャドーイングにも利用できます。

## 🧩 HYDRA-UMC での役割

**HYDRA-UMC-HIL-BRIDGE** は制御インターフェースと、実機または模擬のロボットの間に位置します。実機モードでは、デジタルツインがその関節に対して新しいインターロック証明書を署名したときだけコマンドが関節を動かし、シミュレーションモードでは位置をミラーします。判断を行うだけで、実コントローラーやツインへのトランスポートはこれからです。

> **プラットフォーム：** この README の「CM5」は、現在動作している試験用ベンチを指します。HYDRA-UMC の目標プラットフォームは NVIDIA Jetson Orin NX 16 GB ですが、これは製作も試験もされていない設計です。

## 🏛️ アーキテクチャ

`BRIDGE` でのモードベースの分岐、および `Real Mode` パス上の安全
インターロックのゲートは、今日すでに実際に動作しています
（`bridge.rs`/`interlock.rs`）。実際のライブプロセスではなく、メモリ内
のシンクへルーティングします。実際の `APP`、`TWIN`、`CORE` プロセスに
実際の接続を通じて触れる部分はすべて、今後の課題のままです。

<p align="center">
  <img src="images/architecture.svg" alt="HYDRA-UMC-HIL-BRIDGE architecture" width="100%">
</p>

<details>
<summary>図のテキスト版（Mermaid）</summary>

```mermaid
flowchart LR
    APP["Control Interface - 計画中"] --> BRIDGE["HIL-BRIDGE - 実際の v0 ルーティング"]
    BRIDGE -- Simulation Mode --> TWIN["HYDRA-UMC-TWIN - 計画中"]
    BRIDGE -- "Real Mode（インターロック適用 - 実際の v0）" --> CORE["HYDRA-UMC Core (STM32) - 計画中"]
    CORE -- Feedback --> BRIDGE
    TWIN -- Feedback --> BRIDGE
    BRIDGE --> APP
```

</details>

**この作りにした理由**

* **本ブリッジに `hardware/`/`firmware/`/`os/` フォルダがない理由。** 純粋なソフトウェアです——既存のハードウェア（実際のアプリ、実際の HYDRA-UMC ファームウェア）をデジタルツインに橋渡しするだけで、独自の基板を持ちません。
* **HYDRA-UMC-TWIN のサブモジュールではなく兄弟プロジェクトである理由。** ハードウェア・イン・ザ・ループのブリッジは、その瞬間に HYDRA-UMC-TWIN 自身のレンダリング/物理ループが何をしていようとも、独立して動作し続ける（そして実際のデバイスのコマンドを流し続ける）必要があります——独立したプロセスであることにより、ツインの再起動が進行中の実際のコマンドを取りこぼすことはありません。
* **エコシステムの他の部分との関係。** HYDRA-UMC-SUITE、HYDRA-UMC-ANDROID-CONTROL、HYDRA-UMC-IOS-CONTROL が、HYDRA-UMC-TWIN をあたかも実際の HYDRA-UMC-SERVER に支えられたセルであるかのように制御できるようにします——同じ制御インターフェースで、対象がシミュレーションであるという違いだけです。
* **インターロックがツイン自身の `collision_imminent` フラグを信頼しつつ、最小クリアランスを加えてフェイルクローズにする理由。** ツインがリスクを報告する時点で実際の幾何/物理の推論はすでに済んでいるため、ブリッジは衝突を再導出しません。ただし、1 ミリメートルで「衝突なし」と言うツイン、NaN の距離、レポートがないことは、経路が空いているという主張にはならないため、コマンドをブロックします（`MIN_CLEARANCE_M` = 5 cm。保守的な下限であり認証済みの距離ではありません。それはファームウェアの責任です）。HYDRA-UMC-SAFETY-ZONES の検出と強制の境界をどう反映しているかは、`interlock.rs` のモジュールドキュメントを参照してください。
* **`Simulation` モードが決してインターロックの対象にならない理由。** 実際のハードウェアではなくツインへコマンドをルーティングすることの意味そのものが、予測された衝突を安全に観察できるようにすることです——そこでブロックしてしまうと、この機能が支えるはずの目的そのものが失われます。
* **`CommandSink` が今日、メモリ内実装 `RecordingSink` のみを持つトレイトである理由。** 実際の gRPC/WebSocket トランスポートはまだ存在しません（`Cargo.toml` 自身のコメントを参照）——`RecordingSink` はその点について正直です：送信を依頼された内容を記録するだけで、どこにも送信しません。これは HYDRA-UMC-SAFETY-ZONES の `NullEStopRequester` と同じ考え方です。
* **`CommandSink::send()` が `()` ではなく `Result` を返す理由。** 実際のトランスポートは、インターロックがコマンドを通過させたかどうかとは無関係に、配送に失敗する（タイムアウト、切断）ことがあります——`send()` が失敗しえないなら、ブリッジには実際には届いていないコマンドについて成功を主張することを避ける手段がありません。`SimulatedTransport` は、実際のトランスポートの完成を待たずとも、この失敗経路を今日から実際にテスト可能にするために存在します。
* **`TransportFailure` が `BlockedByInterlock` とは別の `RouteOutcome` である理由。** どちらも「起きなかった」という点では同じですが、種類が異なります——一方は意図的な安全上の拒否（インターロックが転送しないと決定した）、もう一方はベストエフォートの配送が単に完了しなかったというものです。これらを汎用的な失敗にまとめてしまうと、実際にどの安全層がコマンドを止めたのかが分からなくなります——デバッグに有用であり、両者を異なる扱いにする将来のポリシー（トランスポート失敗のリトライは妥当だが、インターロックによるブロックの後のリトライは妥当ではない）にも有用です。

## 🖼️ スクリーンショット

テストベンチで架空のサンプルデータを使って撮影したもので、実際の設備は接続されていません。

<p align="center">
  <img src="images/screenshots/route.png" alt="コマンドの振り分け" width="100%">
</p>

<p align="center"><em>`route` はシミュレーションモードでコマンドをツインに送り、ツインが衝突を報告すると実機への転送を拒否します。</em></p>

## ✨ 機能

* 🔑 **任意の Bearer トークン：** ループバックでは API にトークンは不要で、ループバック以外では `serve` はトークンなしでは起動しません（`--token-file` または `HYDRA_UMC_HIL_BRIDGE_TOKEN`）。トークンを設定すると、すべてのリクエストが `Authorization: Bearer <token>` を送る必要があります（一定時間での比較）。マニフェストのヘルスパスである `GET /stats` だけは開いたままです。*(実装済み)*
* 🛡️ **安全インターロック（v0）：** 実際の `route` サブコマンドは、ツインのリスクレポートが衝突切迫を示すたびに、実際のハードウェア宛てのコマンドをブロックします——今日実際に何が動くのかは下記「正直な現状確認」を参照してください。
* 🧯 **インターロックはフェイルクローズです（v0）：** `real` モードでは、経路が空いていると伝えるツインのリスクレポートがある場合にだけコマンドを転送します。レポートがなければブロックされ（省略すると以前は「衝突なし」とみなされ、ハードウェアに届いていました）、距離が NaN の場合もブロックされ、ツインが `collision_imminent` を立てていなくても余裕が 5 cm 未満ならブロックされます（`MIN_CLEARANCE_M`）。`--clear-distance メートル` で CLI に空きありのレポートを渡せます。16 KB を超えるリクエストボディは `413` で拒否されます。同じリクエストで呼び出し側が送るレポートは、ツインのトランスポートができるまでは呼び出し側の申告のままです。*（実装済み）*
* 🔏 **実機コマンドは双子が認証し、すべての指令が記録されます:** `real` モードでは、コマンドを通す報告は呼び出し側が書いたものではなくなりました。リクエストには `certificate` が含まれます。これは HYDRA-UMC-TWIN の Ed25519 鍵で、まさにその関節と位置について署名されたリスク報告です。ブリッジは公開鍵だけを持ち(`--twin-public-key-file`)、偽造されたもの、別のコマンド用のもの、2 秒より古いもの(`--certificate-max-age-ms`)、すでに使われたものを拒否します。鍵が設定されていなければ実機モードはすべてのコマンドを止め、`--allow-unsigned-risk`(試験台専用、起動のたびに表示)は呼び出し側の報告を再び信用します。実機への指令は、判断される前に必ず記録されます(`X-Hydra-Caller` からの呼び出し元、相手のアドレス、Bearer トークンの提示の有無、証明書、結果)。`--audit-log ファイル` を指定するとファイルに追記され、記録を書けない場合は指令が拒否されます。`GET /audit` は直近の記録を一覧します。固定のテストベクトル(独立した RFC 8032 実装で確認済み)を両方のリポジトリが検証します。*(実装済み、実際の双子のバイナリで試験済み、ハードウェアでは未検証)*
* ✅ **実ロボットが動く前のツインの「pass」判定（`require_twin_pass`、既定はオフ）：** スイッチがオンのとき、実コマンドは、その軌道に対するツインの署名付き判定（`POST /dryrun/trajectory`）と、その判定が作られたサンプルがリクエストに含まれている場合にのみ転送されます。ブリッジはサンプルのSHA-256を再計算し、Ed25519署名を `--twin-public-key-file` に対して、ロボット（`--twin-robot-id`）、有効期間、そしてコマンドがまだ送られていない軌道上の点であることを確認します。`fail` と `incomplete` は何も許可しません。`--require-twin-pass` でオンにしてロックします。それ以外では HYDRA-UMC-SERVER の管理者が `POST /settings/twin-pass`（確認が必要）で変更し、`--twin-pass-file` が値を保持します。[`docs/TWIN_PASS.md`](docs/TWIN_PASS.md) を参照してください。
* ⏱️ **実機コマンドは期限付きの貸与で、期限が切れるとブリッジが自分で関節を停止します:** コマンドは `issued_at_ms`、`valid_for_ms`(最大 1000 ms、`--max-valid-for-ms`)、`seq` を持ちます。期限切れ、未来の時刻、長すぎるもの、その関節の直前より新しくないものは、証明書を消費する前にブロックされます。期限が切れるまでに新しい有効なコマンドが届かなければ、生産者が生きていてもいなくても、ウォッチドッグが関節を停止し、監査に記録し、`GET /stats` に数えます。窓のない実機コマンドは `--allow-undated-commands` を付けない限り拒否されます(起動のたびに通知)。*(記録するだけの送り先に対して実装済み、まだトランスポートなし。ハードウェアでは未検証)*
* 📐 **関節と可動範囲はロボットの URDF から読み込み、リクエストは複数のワーカーで処理します:** `serve --urdf ファイル` は、URDF にない関節、固定関節、`<limit>` の範囲外の位置に対する実機コマンドを、証明書が消費される前にブロックします(`GET /stats` の `outsideLimits`)。`serve --workers N`(既定 8)では、リクエストを途中までしか送らないクライアントが占有するのはワーカー 1 つだけでブリッジ全体ではなく、実機の指令は引き続き 1 件ずつ判定されます。*(実装済み・実機に対しては未実施)*
* 🚧 **ツインの衝突予測のシャドウ問い合わせ（既定はオフ）：** `serve --collision-shadow`（と `--twin-url`）を付けると、ブリッジは実コマンドを配信するたびに、ゾーンまたはロボット自身への接触をツインが予測するかを問い合わせ、その答えを監査ログ、`GET /stats`、ヘッダー `X-Collision-Shadow` に記録します。通知のみで、コマンドをブロックしたりインターロックの判断を変えたりすることはなく、答えのないツインは `clear` ではなく `failed` になります。実機では未検証です。
* 🌉 **双方向ブリッジ（v0、まだトランスポートなし）：** 実際のモードベースルーティング（実際/シミュレーション）と実際の無条件ミラーリングはすでに存在します。実際の HYDRA-UMC-TWIN や HYDRA-UMC コントローラーへの実際の gRPC/WebSocket 接続はまだありません。
* ⚡ **ゼロレイテンシーミラーリング（部分的）：** 実際の `mirror` サブコマンドは、今日はコマンドをメモリ内の記録用シンクへミラーリングします。実際のネットワーク接続上での「ゼロレイテンシー」はまだ今後の課題です。
* 📡 **統一プロトコル（計画中）：** 高速なローカル同期には gRPC を、リモート監視には WebSocket を使用します——意図的に、まだどのネットワークトランスポートも接続されていません（`Cargo.toml` を参照）。
* 🧪 **ハードウェアなしでテスト可能なフェイルセーフ・トランスポート（v0）：** `CommandSink::send()` は今では実際の `Result` を返し、`SimulatedTransport` はタイムアウトまたは切断されたリンクをモデル化できます。ブリッジはコマンドが実際には届いていないのに届いたと主張することは決してなく、独立した `TransportFailure` という結果を報告します——`route` の `--transport-latency-ms`/`--transport-timeout-ms`/`--transport-disconnected` で実際に発生させて確認できます。
* 🌐 **HTTP JSON API（v0）：** `serve [--addr ADDR] [--port PORT]`（デフォルト `127.0.0.1:8113`）は、同じルーティング/ミラーリングロジックを実際のブロッキング `tiny_http` サーバー経由で `POST /route`、`POST /mirror`、`GET /stats` として公開します——デプロイされた CM5 の `systemd/hydra-umc-hil-bridge.service` ユニットが実行するのと同じバイナリです（ループバックのみ）。完全なリクエスト/レスポンス契約は [`docs/CLI_REFERENCE.md`](docs/CLI_REFERENCE.md) を参照してください。
* 🚧 **衝突シャドウを強制できる（既定ではオフ）：** `--collision-shadow-enforce` を付けると、実機コマンドをルーティングする前に、`--collision-shadow-timeout-ms` の待ち時間内でツインに問い合わせます。接触が予測されればコマンドは拒否され（`409`）、時間内に応答がない場合も拒否されます（`503`）。確認なしでコマンドが送られることはありません。シミュレーションのコマンドは問い合わせません。実ロボットでは未検証です。
* 🩺 **統一された `GET /health`（既定では閉じています）：** `serve --health-open`（または `HYDRA_UMC_HIL_BRIDGE_HEALTH_OPEN=1`）を指定すると、サービスは `GET /health` に `{"status": "ok", "service": ..., "version": ...}` で応答します。ファミリーのすべてのサービスで同じ本文です。スイッチがなければ、ルートは存在しないルートと同じく `404` を返します。ループバック以外の呼び出し元はサービスのベアラートークンが必要で、本文にはパス・設定・秘密情報は含まれません。
* 🪪 **HYDRA-UMC-SERVER の ID（既定ではオフ）:** `serve --identity-key-file FILE`（または `HYDRA_UMC_HIL_BRIDGE_IDENTITY_KEY_FILE=FILE`）を指定すると、サービスは自身のトークンに加えて、サーバーがログイン時に発行する署名付きトークンを受け付けます。閲覧者は読み取りだけで変更はできず、資格情報のないリクエストはループバックでも拒否されます。スイッチがなければ何も変わりません。
* 🛟 **ほかに依存しない停止：** ウォッチドッグは専用スレッドを持ち、本文を送らないクライアントはワーカーを占有せず、届かなかった停止は再送し、応答のない指令は監視を続け、`SIGTERM` ではプロセス終了前に関節を停止し、未知のオプションがあると起動しません。*(実装済み。実機では未検証)*

**正直な現状確認 —— 今日実際に動くもの：** `route --mode real|simulation --joint 名前 --position 値 [--collision-risk] [--distance メートル] [--transport-latency-ms MS] [--transport-timeout-ms MS] [--transport-disconnected]` は実際のルーティング判断を行います——`simulation` モードは常に送信し、`real` モードは ツインのリスクレポートが無い場合、`--collision-risk` が指定された場合、距離が NaN の場合、または余裕が 5 cm 未満の場合にコマンドをブロックする実際の安全インターロック（`--clear-distance メートル` で安全なレポートを渡せます）の対象になります。`mirror --joint 名前 --position 値` はコマンドを無条件にミラーリングします。`serve` は、一度きりの CLI 呼び出しの代わりに、両方を実際の HTTP JSON 経由でも公開します。3つとも既定ではメモリ内の受信先（`RecordingSink`、実際のコントローラーや実際の HYDRA-UMC-TWIN インスタンスではない）へルーティングされ、上記のトランスポートフラグが渡された場合は実際に失敗しうる（タイムアウト/切断）`SimulatedTransport` へルーティングされます——まだ gRPC/WebSocket トランスポートは存在しません。実際に出荷済みの内容は [`CHANGELOG.md`](CHANGELOG.md) を、すべてのコマンド/エンドポイントは [`docs/CLI_REFERENCE.md`](docs/CLI_REFERENCE.md) を、まだ残っている作業は下記のロードマップを参照してください。

## 🔒 セキュリティと安全

| 脅威 | 防御 | 場所 |
|---|---|---|
| 衝突に向かって関節を動かす | 実機モードのコマンドには、ツインが署名した ed25519 のインターロック証明書（ドメイン `hydra-umc-interlock-certificate-v1`）が必要で、古さは 2000 ms 以内（`--certificate-max-age-ms`）、未来方向は 1000 ms 以内、再利用不可（8192 個のナンスを記憶）、クリアランスは 0.05 m 以上です | `certificate.rs`, `interlock.rs` |
| 証明書なし・日付なし・有効期間が巨大なコマンド | 実機モードで `--twin-public-key-file`（または `HYDRA_UMC_HIL_BRIDGE_TWIN_KEY_FILE`）がなければ全コマンドがブロックされます。`--allow-unsigned-risk` はベンチ用の設定で、日付のないコマンドには `--allow-undated-commands` が必要、有効期間は `--max-valid-for-ms` で上限が付きます | `main.rs` |
| 未知または範囲外の関節、リンクの喪失 | `--urdf`（または `HYDRA_UMC_HIL_BRIDGE_URDF`）が関節と範囲を定義し、なければ範囲の確認はありません。ウォッチドッグ（50 ms 周期）は、ワーカースレッドが忙しくてもリースが切れた関節を停止します | `limits.rs`, `server.rs`, `watchdog.rs` |
| 匿名アクセス、大きなボディ、遅いリクエスト | 16 文字以上の Bearer トークン（`HYDRA_UMC_HIL_BRIDGE_TOKEN` または `--token-file`）。ボディは最大 16 KiB（`413`）、ワーカーは既定 8（`--workers`、1〜256）、各判断は 200 件の監査リングに入ります（`--audit-log` でファイルにも保存） | `access.rs`, `server.rs`, `audit.rs` |

**絶対にしないこと：** 実機モードでは新しい署名付き証明書なしに関節を動かすことはなく、実際のロボットはまだ動かしていません。

## 🔌 インターフェース

`127.0.0.1:8113` の HTTP API とコマンドラインがあり、どちらも同じ判断ロジックに届きます。`Content-Type` は必須です（なければ `415`）。詳しくは `docs/CLI_REFERENCE.md` を参照してください。

| トピックまたはルート | 内容 |
|---|---|
| `POST /route` | 関節（実機または模擬）へのコマンドを判断 |
| `POST /mirror` | 実機側と仮想側で位置をミラー |
| `GET /stats`, `GET /audit` | カウンターと直近の判断のリング |
| `serve` | `serve [--addr 127.0.0.1] [--port 8113] [--workers N] [--token-file FILE]`。単発のコマンドラインは `--joint --position --mode --collision-risk --distance --clear-distance` を取ります |

## ⚙️ 設定

| 変数 | 既定値 | 設定する内容 |
|---|---|---|
| `HYDRA_UMC_HIL_BRIDGE_TOKEN`, `--token-file` | トークンなし | Bearer トークン（16 文字以上） |
| `HYDRA_UMC_HIL_BRIDGE_TWIN_KEY_FILE`, `--twin-public-key-file` | 未設定 | ツインの公開鍵。なければ実機モードは全コマンドをブロック |
| `HYDRA_UMC_HIL_BRIDGE_ALLOW_UNSIGNED_RISK` | `0` | `1` で証明書なしのコマンドを受け付ける（ベンチ専用） |
| `HYDRA_UMC_HIL_BRIDGE_ALLOW_UNDATED_COMMANDS`, `--max-valid-for-ms` | オフ | 日付のないコマンドの受け入れ、コマンドの有効期間の上限 |
| `HYDRA_UMC_HIL_BRIDGE_URDF`, `--urdf` | 未設定 | 関節と範囲を検査する URDF |
| `HYDRA_UMC_HIL_BRIDGE_AUDIT_LOG`, `--audit-log` | リングのみ | 監査エントリーをこのファイルにも保存 |
| `--certificate-max-age-ms`, `--workers` | `2000`, `8` | 証明書の古さの上限、ワーカースレッド数（1〜256） |

いずれも初期状態ではオフのスイッチが三つ増えました。`--safety-zones-url`（`--safety-zones-token-file`、`--safety-zones-timeout-ms`、`--safety-zones-max-age-ms`（既定 5000）と併用）は HYDRA-UMC-SAFETY-ZONES の状態をインターロックの条件に加えます。実機コマンドは、ゾーン監視が最近 `READY` と答えている間だけ先に進み、それ以外の状態・無応答・古い状態は拒否されます（`409`、`503`）。`--record-url`（`--record-session`、`--record-token-file` と併用）は、判断した各コマンドと測定した各位置を 1 つのセッションとして HYDRA-UMC-DATALAKE へ送り、その応答を待つことはありません。`--replay` は `POST /replay` を追加し、セッションを読み戻してシミュレーションモードでのみ再実行し、現在の URDF の範囲と比較します。`GET /metrics` は拒否の理由ごとの件数（`hydra_umc_hil_bridge_refused_total`）と、モードごとの `/route` の応答時間をヒストグラムで返します。

## 🚀 クイックスタート

最近の安定版 Rust ツールチェーン（`cargo`）が必要です。Python 3 はプロジェクトのツールにだけ必要です。

```bash
cargo test                                                    # 299 tests, no hardware
bash run.sh        # Linux, macOS (run.bat on Windows)
cargo run --release -- serve --port 8113 --token-file token.txt   # real mode also needs --twin-public-key-file
```

## 🧪 テスト

`cargo test` で Rust のテスト 299 件を実行します。テストは `src/` のモジュール内にあり、ハードウェアもネットワークも不要です。

CI は `HYDRA_UMC_CI=1 python tools/ci_validate.py` を実行し、マニフェスト、文書、8 つの README、図を検査します。

## 🏗️ ビルドとリリース

Rust ツールチェーン（`cargo`/`rustc`、[rustup](https://rustup.rs) 経由で
インストール）と Python 3.10+（`bump_version.py` と `tools/ci_validate.py` に使用）が必要です。

```bash
# Linux / macOS
./build.sh   # 、`cargo test`（299 件のテスト）、その後 `cargo build --release`
./run.sh     # target/release/hydra-umc-hil-bridge を実行し、名前 + バージョン + 役割を表示
```

```bat
:: Windows
build.bat
run.bat
```

`build.sh`/`build.bat` はバージョンを変更せず（上げるのは `python tools/hydra_project_tool.py bump` だけです）、実際のテストスイートを
実行し、その後 release バイナリをビルドします。

実際の `route` および `mirror` サブコマンド：

```bash
./run.sh route --mode real --joint shoulder --position 0.5 --clear-distance 2.0
# SENT: recorded only, no controller is connected (nothing moved)

./run.sh route --mode real --joint shoulder --position 0.5
# BLOCKED: safety interlock refused to forward to real hardware (no twin risk report: a real command is not forwarded without one)

./run.sh route --mode real --joint shoulder --position 0.5 --collision-risk --distance 0.02
# BLOCKED: safety interlock refused to forward to real hardware (twin reports imminent collision at 0.020m)

./run.sh route --mode simulation --joint shoulder --position 0.5 --collision-risk --distance 0.02
# SENT: routed to HYDRA-UMC-TWIN (simulation)

./run.sh mirror --joint elbow --position -0.3
# MIRRORED: joint 'elbow' = -0.300000 shadowed into the twin

./run.sh route --mode real --joint shoulder --position 0.5 --clear-distance 2.0 --transport-timeout-ms 100 --transport-latency-ms 500
# TRANSPORT FAILURE: command was not confirmed delivered (transport timed out after 100ms)

./run.sh route --mode real --joint shoulder --position 0.5 --clear-distance 2.0 --transport-disconnected
# TRANSPORT FAILURE: command was not confirmed delivered (transport is disconnected)
```

`route` は成功時に終了コード `0`、安全インターロックによってブロック
された場合は `1`（これはエラーではなく、実際の意味のある結果です）、
不正な入力の場合は `2`、トランスポート失敗（インターロックは通過した
が配送が確認されなかった）の場合は `3` で終了します。`mirror` は `0`、
`2`、または `3` で
終了します。

同じルーティング/ミラーリングロジックは、実際の HTTP JSON 経由でも
到達できます：

```bash
./run.sh serve --addr 127.0.0.1 --port 8113
# [hil-bridge] HTTP API listening on 127.0.0.1:8113
# [hil-bridge] POST /route, POST /mirror, GET /stats

curl -X POST http://127.0.0.1:8113/route \
    -H 'Content-Type: application/json' \
    -d '{"mode":"simulation","joint":"shoulder","position":1.0}'
# "SentSimulation"
```

完全な `POST /route`/`POST /mirror`/`GET /stats` リクエスト/レスポンス
契約は [`docs/CLI_REFERENCE.md`](docs/CLI_REFERENCE.md) を参照してくだ
さい——これはデプロイされた CM5 の
`systemd/hydra-umc-hil-bridge.service` ユニットが実行するのと同じバイ
ナリです。

`Cargo.toml` は今のところ意図的に、実際の HTTP JSON サーフェスに使う
`tiny_http`/`serde`/`serde_json` 以外の外部クレートを含んでいません
——実際の gRPC/WebSocket トランスポート作業が始まった際に他に何が
追加されるかについては、その内部のコメントを参照してください。

## 🩺 トラブルシューティング

| 表示 | 原因 | 対処 |
|---|---|---|
| every command is blocked in real mode | ツインの公開鍵が指定されていません | `--twin-public-key-file` を指定します（ベンチでのみ `--allow-unsigned-risk`） |
| a certificate is refused | 2000 ms より古い、未来すぎる、再利用された、またはクリアランスが 0.05 m 未満です | コマンドごとにツインに新しく署名させ、両側の時計を近づけます |
| `415`, `413` | `Content-Type` がないか、ボディが 16 KiB を超えています | `Content-Type: application/json` とより小さなボディを送ります |

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of HYDRA-UMC-HIL-BRIDGE" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
HYDRA-UMC-HIL-BRIDGE/
├── src/
│   ├── bridge.rs                                経路とミラーの判断
│   ├── certificate.rs                           署名付きインターロック証明書（ed25519）
│   ├── interlock.rs limits.rs                   インターロック規則と URDF の関節制限
│   ├── server.rs                                HTTP API、ワーカー、ウォッチドッグ
│   ├── collision_shadow.rs                      ツインに衝突予測をシャドウで問い合わせる
│   ├── watchdog.rs                              リース切れで関節を停止
│   ├── access.rs audit.rs                       Bearer トークンと監査リング
│   └── protocol.rs main.rs                      メッセージ形式、CLI、起動
├── docs/                                        コマンドラインのリファレンスとインターロック証明書
├── tests/                                       プロセスとしてのテスト
├── systemd/                                     CM5 用のサービスユニット
├── tools/                                       ビルド・テスト実行、バージョン引き上げ、CI 検証、README と図の生成・検査
├── images/                                      README のバナーとスクリーンショット
├── .github/                                     CI ワークフローと Issue テンプレート
├── hydra-umc.project.json                       マニフェスト：バージョン・成熟度・ファミリー
├── CHANGELOG.md                                 各バージョンの変更点
├── build.sh build.bat                           ビルドスクリプト（バージョンは変えません）
├── build-test.sh build-test.bat                 ビルドスクリプト（バージョンは変えません）
├── test.sh test.bat                             テストを実行
├── Cargo.toml / Cargo.lock                      Rust パッケージと固定した依存関係
├── bump_version.py / bump_manifest_version.py   明示的なバージョン引き上げ
├── run.sh run.bat                               サービスを起動
└── SECURITY.md SUPPORT.md CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE LICENSE.md
```

</details>

## 🗺️ ロードマップと既知の制限

**現時点の既知の制限**

* **フェーズ 1：** リアルタイムハードウェアテレメトリとのデジタルツイン同期、サブ 10ms の遅延。
* **フェーズ 2：** 産業グレードのシミュレーター（Isaac Sim）との Physics Replica 統合、変形体サポート。
* **フェーズ 3：** 分散型フェイルオーバーと早期センサー劣化検知のためのノード自己修復自動化パターン。
* **フェーズ 4：** マルチコントローラー HIL 同期（スウォーム HIL）とフォトリアリスティックな合成データ生成のサポート。

## 🌍 言語

この README とリポジトリの文書は、英語・スペイン語・ドイツ語・フランス語・イタリア語・日本語・中国語・ポルトガル語（ポルトガル）の 8 言語で提供されています。8 つのファイルは同時に書かれ、同じ節と同じリンクを持つことを CI が確認します。 このリポジトリには独自の画面もメッセージカタログもないため、翻訳すべきインターフェース文字列はありません。

## 🔗 関連プロジェクト

本プロジェクトは、同じ作者(JuanenRac / Electro Hobby 3D)による HYDRA-UMC ロボティクスエコシステムの一部です。リクエストが実はこの中のどれかについてのものである可能性があるため、知っておく価値があります。

**親プロジェクト**
- **[HYDRA-UMC-TWIN](https://github.com/JuanenRac/HYDRA-UMC-TWIN)** — デジタルツインエンジンの統合ハブ、実際のバージョン互換性同期契約付き。本リポジトリは、その自身のデジタルツインエンジン内における特定のシミュレーションサービスとして、この親の一部を成す。

**兄弟プロジェクト** —— HYDRA-UMC-TWIN 自身のデジタルツインエンジンにおける他のシミュレーションサービス
- **[HYDRA-UMC-PHYSICS-REPLICA](https://github.com/JuanenRac/HYDRA-UMC-PHYSICS-REPLICA)** — 実際の URDF サブセットに対する、実際の順運動学と関節限界検証。
- **[HYDRA-UMC-SYNTHETIC-DATA-GEN](https://github.com/JuanenRac/HYDRA-UMC-SYNTHETIC-DATA-GEN)** — YOLO/COCO アノテーションのエクスポート機能を持つ、実際のプロシージャル 2D シーンジェネレーター。

**直接関連**
- **[HYDRA-UMC-STUDIO](https://github.com/JuanenRac/HYDRA-UMC-STUDIO)** — リアルタイムのマルチロボット 3D 可視化を備えたウェブ制御ダッシュボード ——実際のトランスポートが存在すれば、あたかも物理ロボットであるかのように本ブリッジ経由でコマンドを送信できる 3 つのクライアントインターフェースのひとつ。
- **[HYDRA-UMC-SUITE](https://github.com/JuanenRac/HYDRA-UMC-SUITE)** — 複数のサーバーを同時に扱えるデスクトップ(PySide6)スウォームコマンドセンター、スタンドアロン実行ファイルとしてパッケージ化 ——実際のトランスポートが存在すれば、あたかも物理ロボットであるかのように本ブリッジ経由でコマンドを送信できる 3 つのクライアントインターフェースのひとつ。
- **[HYDRA-UMC-ANDROID-CONTROL](https://github.com/JuanenRac/HYDRA-UMC-ANDROID-CONTROL)** — 生体認証ログインとペアリングされた Wear OS コンパニオンを備えたネイティブ Android 制御アプリ ——実際のトランスポートが存在すれば、あたかも物理ロボットであるかのように本ブリッジ経由でコマンドを送信できる 3 つのクライアントインターフェースのひとつ。
- **[HYDRA-UMC-IOS-CONTROL](https://github.com/JuanenRac/HYDRA-UMC-IOS-CONTROL)** — リアルタイム WebSocket 同期を備えた iOS/iPadOS 制御アプリ(SwiftUI) ——実際のトランスポートが存在すれば、あたかも物理ロボットであるかのように本ブリッジ経由でコマンドを送信できる 3 つのクライアントインターフェースのひとつ。
- **[HYDRA-UMC-SERVER](https://github.com/JuanenRac/HYDRA-UMC-SERVER)** — すべての制御クライアントが実際に通信する、本物のヘッドレスバックエンド(REST/WebSocket) ——これら 3 つのクライアントインターフェースすべての背後にあるバックエンドであり、トランスポートが存在すれば本ブリッジ自身の `route --mode real` が最終的に対象とする実際のコントローラー。

**エコシステムの他のプロジェクト**

*コアハードウェア&プラットフォーム*
- **[HYDRA-UMC](https://github.com/JuanenRac/HYDRA-UMC)** — ロボットアームのマザーボードの設計——NVIDIA Jetson Orin NX ホスト + デュアルコア STM32H757(CM5 はパイロット試験台として残る)、CAN-OTA/SPI-OTA 経由で最大 8 本のツールアームを統括することを目指す(ファームウェアは初期段階で、実装済みの基板はまだない)。
- **[HYDRA-UMC-OS](https://github.com/JuanenRac/HYDRA-UMC-OS)** — CM5 向けの再現可能な Raspberry Pi OS プロダクト層——読み取り専用エージェント、検証済み設定/プロファイル、WiFi 初回接続プロビジョニング。
- **[HYDRA-UMC-SDK](https://github.com/JuanenRac/HYDRA-UMC-SDK)** — すべてのブリッジが自身のコマンドを検証する共有 JSON-Schema 契約とソフトウェアのジョブゲート境界(認証済みの安全機能ではない)。
- **[HYDRA-UMC-CONNECTOR-HUB](https://github.com/JuanenRac/HYDRA-UMC-CONNECTOR-HUB)** — 外部マシン用コネクタのための宣言的アダプターマニフェストのレジストリとバリデーター。SDK 自身の契約という発想を外部マシンにまで拡張し、産業用ゲートウェイ系のプロジェクトを置き換えることはありません。

*コアバックエンド&クライアント*
- **[HYDRA-UMC-DSI](https://github.com/JuanenRac/HYDRA-UMC-DSI)** — 本体搭載の 7 インチ DSI タッチスクリーン向けネイティブタッチ UI、CM5 自体に組み込み。
- **[HYDRA-UMC-EDITOR-URDF](https://github.com/JuanenRac/HYDRA-UMC-EDITOR-URDF)** — 完成したモデルを STUDIO 自身のカタログへ送信するデスクトップ用グラフィカル URDF 作成/編集ツール。
- **[HYDRA-UMC-EDITOR-STL](https://github.com/JuanenRac/HYDRA-UMC-EDITOR-STL)** — HYDRA-UMC-EDITOR-URDF も編集する同じモデルカタログ内で、実在するパーツを変換/置換/削除/追加するデスクトップ STL モデルエディタ。
- **[HYDRA-UMC-BRIDGE-AMR](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-AMR)** — VDA 5050 MQTT パブリッシャーによる AGV/AMR フリートの調整境界(エミュレートしたフリートに対してのみテスト済み)。
- **[HYDRA-UMC-BRIDGE-CNC](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-CNC)** — GRBL ステータス/制御バイトへのアクセスを持つ、CNC セルの高レベルコーディネーター(エミュレーターに対してのみテスト済み)。
- **[HYDRA-UMC-BRIDGE-DROIDS](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-DROIDS)** — Boston Dynamics Spot コマンド送信機能を持つ、脚型/ヒューマノイドドロイドの調整境界(エミュレーターに対してのみテスト済み)。
- **[HYDRA-UMC-BRIDGE-LASER](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-LASER)** — キー/筐体/インターロックの GPIO 信号 3 系統を読み取るレーザーセルのコーディネーター(模擬チップに対してのみテスト済み。レーザーの武装や発射はできない)。
- **[HYDRA-UMC-BRIDGE-OPENPNP](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-OPENPNP)** — OpenPnP ピックアンドプレースの基板フローを安全に統括する高レベルコーディネーター。
- **[HYDRA-UMC-BRIDGE-PRINTER3D](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-PRINTER3D)** — 実際にゲート制御されたジョブコマンドを持つ、Moonraker/Klipper 3D プリンター向けの安全な調整境界。
- **[HYDRA-UMC-BRIDGE-ROS2](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-ROS2)** — 遅延インポートの rclpy ROS 2 トランスポートを持つコーディネーター(ROS 2 環境ではまだ実行していない)。
- **[HYDRA-UMC-BRIDGE-UAV](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-UAV)** — MAVLink コマンド送信機能を持つ、カメラ搭載 UAV の調整境界(エミュレーターに対してのみテスト済み)。

*URTC ツールプラットフォーム*
- **[URTC](https://github.com/JuanenRac/URTC)** — 物理的な Universal Robot Tool Controller 基板向けファームウェア、CAN バス経由の 25 以上のツールプロファイル。
- **[URTC-FLASHER](https://github.com/JuanenRac/URTC-FLASHER)** — URTC 基板用のデスクトップ GUI 書き込みツール、CAN-OTA およびフルチップ SWD/JTAG。
- **[URTC-TESTER](https://github.com/JuanenRac/URTC-TESTER)** — URTC 基板向けのデスクトップ CAN バスライブ診断ツール、ツールプロファイルごとに 1 パネル。
- **[URTC-WEB-STUDIO](https://github.com/JuanenRac/URTC-WEB-STUDIO)** — Web Serial API を使ったブラウザベースの URTC-TESTER の代替、ローカルインストール不要。
- **[URTC-GATEWAY](https://github.com/JuanenRac/URTC-GATEWAY)** — URTC の CAN バスの前に置くゲートウェイ：許可する識別子のリスト、レート制限、セッション鍵。コンピューター上でテスト済みで、実際のバスではまだ試していません。

*ビジョン AI ノード(Hailo-8)*
- **[HYDRA-UMC-VISION-NODE](https://github.com/JuanenRac/HYDRA-UMC-VISION-NODE)** — Hailo-8 ビジョンパイプラインの統合ハブ、段階ごとの実際のハードウェア準備状況チェック付き。
- **[HYDRA-UMC-DETECTION-HEF](https://github.com/JuanenRac/HYDRA-UMC-DETECTION-HEF)** — Hailo アーキテクチャ/チェックサムによる安全読み込み検証を備えた、実際のコンパイル済みモデルレジストリ。
- **[HYDRA-UMC-VISION-STREAMER](https://github.com/JuanenRac/HYDRA-UMC-VISION-STREAMER)** — 実際の HailoRT 統合境界を持つ、実際の GStreamer パイプライン + MediaMTX 設定生成器。
- **[HYDRA-UMC-VISUAL-SERVOING-API](https://github.com/JuanenRac/HYDRA-UMC-VISUAL-SERVOING-API)** — ゾーン状態を条件に承認する Position-Based Visual Servoing 補正則。カメラによる姿勢推定はまだない。
- **[HYDRA-UMC-SAFETY-ZONES](https://github.com/JuanenRac/HYDRA-UMC-SAFETY-ZONES)** — ファイルから物体位置を受け取る、ゾーン侵入・キャリブレーション鮮度・E-STOP 要求の v0 ロジック。検出器は接続されておらず、物理 E-STOP もまだ配線されていない。

*コグニティブ AI ノード(Hailo-10)*
- **[HYDRA-UMC-COGNITIVE-NODE](https://github.com/JuanenRac/HYDRA-UMC-COGNITIVE-NODE)** — Hailo-10 コグニティブパイプライン(LLM/VLA/音声オーケストレーション)の統合ハブ。
- **[HYDRA-UMC-VLA-ENGINE](https://github.com/JuanenRac/HYDRA-UMC-VLA-ENGINE)** — Vision-Language-Action モデル向けの、実際のアクショントークンのエンコード/デコードと軌道生成。
- **[HYDRA-UMC-VOICE-UI](https://github.com/JuanenRac/HYDRA-UMC-VOICE-UI)** — 確認ゲート付きの限定的な Watch リレーを備えた、実際の音声フロントエンド(VAD + 意図解析)。
- **[HYDRA-UMC-SEMANTIC-PLANNER](https://github.com/JuanenRac/HYDRA-UMC-SEMANTIC-PLANNER)** — MCU エラーコードに対する、実際のルールベースのタスク分解と意味的エラー復旧。
- **[HYDRA-UMC-DOCS-QA](https://github.com/JuanenRac/HYDRA-UMC-DOCS-QA)** — このエコシステム自身の Markdown ドキュメントに対する、標準ライブラリのみの実際の TF-IDF 文書検索。
- **[HYDRA-UMC-LOCAL-TECHNICIAN](https://github.com/JuanenRac/HYDRA-UMC-LOCAL-TECHNICIAN)** — エコシステム自身のための、ローカルでポリシーゲート付きのAIメンテナンス技術者 — 観察、診断し、修正を提案する;最上位の2つのリスクレベルは意図的にまだ実装されていない。

*オーケストレーション&スウォーム*
- **[HYDRA-UMC-ORCHESTRATOR](https://github.com/JuanenRac/HYDRA-UMC-ORCHESTRATOR)** — 実際の gRPC/Protobuf ヘルスレポート契約とミッションステートマシンを持つ統合ハブ。
- **[HYDRA-UMC-JOB-DISPATCHER](https://github.com/JuanenRac/HYDRA-UMC-JOB-DISPATCHER)** — 実際の HTTP API 上に構築された、優先度ベースの実際のジョブキュー(重複排除付き)。
- **[HYDRA-UMC-NODE-HEALING](https://github.com/JuanenRac/HYDRA-UMC-NODE-HEALING)** — リトライ/バックオフとアイデンティティ不一致検出を備えた、実際の gRPC ベースのフリートヘルスウォッチドッグ。
- **[HYDRA-UMC-PATH-PLANNER-3D](https://github.com/JuanenRac/HYDRA-UMC-PATH-PLANNER-3D)** — 実際の障害物/ワークスペース衝突検証を備えた、実際の RRT ベースの 3D 経路プランナー。
- **[HYDRA-UMC-SWARM-SYNC](https://github.com/JuanenRac/HYDRA-UMC-SWARM-SYNC)** — 複数セルの収束についてプロパティテストされた、実際の CRDT LWW-Element-Map 状態同期。

*データ&分析*
- **[HYDRA-UMC-DATALAKE](https://github.com/JuanenRac/HYDRA-UMC-DATALAKE)** — 実際の取り込み/クエリ HTTP API を備えた、実際の sqlite3 ベースの時系列ストア。
- **[HYDRA-UMC-ANOMALY-DETECTOR](https://github.com/JuanenRac/HYDRA-UMC-ANOMALY-DETECTOR)** — ドリフト監視を備えた、実際の FFT + 統計ベースラインによる異常検知器。
- **[HYDRA-UMC-PRODUCTION-REPORTS](https://github.com/JuanenRac/HYDRA-UMC-PRODUCTION-REPORTS)** — DATALAKE の履歴に対する実際の OEE/稼働率計算、再現可能な CSV エクスポート付き。
- **[HYDRA-UMC-TELEMETRY-COLLECTOR](https://github.com/JuanenRac/HYDRA-UMC-TELEMETRY-COLLECTOR)** — シーケンス重複排除機能を備えた、DATALAKE への実際の CAN/WebSocket 取り込みパイプライン。

*産業用ゲートウェイ*
- **[HYDRA-UMC-GATEWAY-INDUSTRIAL](https://github.com/JuanenRac/HYDRA-UMC-GATEWAY-INDUSTRIAL)** — 実際のコマンド許可リスト/バックプレッシャー層を持つ、産業用プロトコルへ中継する統合ハブ。
- **[HYDRA-UMC-OPCUA-SERVER](https://github.com/JuanenRac/HYDRA-UMC-OPCUA-SERVER)** — 実際のバイナリプロトコルクライアントセッションで検証された、実際の OPC-UA アドレス空間。
- **[HYDRA-UMC-MQTT-BROKER](https://github.com/JuanenRac/HYDRA-UMC-MQTT-BROKER)** — クライアント単位のオプション認証とトピック ACL を備えた、実際の MQTT ブローカー。
- **[HYDRA-UMC-MTCONNECT-ADAPTER](https://github.com/JuanenRac/HYDRA-UMC-MTCONNECT-ADAPTER)** — 縮退モード出力を備えた、実際の MTConnect `/probe` および `/current` XML エンドポイント。

*補完ツール&エコシステム運用*
- **[HYDRA-UMC-DASHBOARD-AI](https://github.com/JuanenRac/HYDRA-UMC-DASHBOARD-AI)** — 誠実な統計フォールバックを備えた、DATALAKE/ANOMALY-DETECTOR 上のスマートサマリーと異常ハイライトパネル。
- **[HYDRA-UMC-TOOL-CLI](https://github.com/JuanenRac/HYDRA-UMC-TOOL-CLI)** — 実際の安定した終了コード契約を持つフリート CLI、HYDRA-UMC-SERVER 自身の API の本物のライブクライアント。
- **[HYDRA-UMC-WATCH](https://github.com/JuanenRac/HYDRA-UMC-WATCH)** — 触覚アラートのパターンとペアリング済みスマートフォンへの音声リレーを備えた WearOS コンパニオンアプリ(物理的なウォッチではまだ実行していない)。
- **[URTC-SMART-RACK](https://github.com/JuanenRac/URTC-SMART-RACK)** — 実際の工具 ID デコードと Smart Idle 予熱ロジックを備えた、基板搭載ラック用ファームウェア。
- **[URTC-VISION-TOOL](https://github.com/JuanenRac/URTC-VISION-TOOL)** — サーマル/RGB 検査ツールヘッド向けの、ファームウェアと実際の Python ビジョンコンパニオン。
- **[HYDRA-UMC-UPDATER](https://github.com/JuanenRac/HYDRA-UMC-UPDATER)** — このエコシステム内のすべてのリポジトリを検出・クローン・更新する、管理用デスクトップツール。
- **[HYDRA-UMC-OS-REBUILDER](https://github.com/JuanenRac/HYDRA-UMC-OS-REBUILDER)** — エコシステムの最新バージョンをプリロードした、書き込み可能なCM5イメージを構築するWindows/Linuxデスクトップツール。Raspberry Pi Imager方式の初回起動Wi-Fi/ユーザー/SSH設定を備える。
- **[HYDRA-UMC-OPS-AGENT](https://github.com/JuanenRac/HYDRA-UMC-OPS-AGENT)** — 保守インシデントコーディネーター: 低権限のエッジ役割がサニタイズされたインベントリ/ヘルスのスナップショットを収集し、コントロールプレーン役割がそれを読み取り専用でレンダリングして AI プロバイダーに診断の提案を依頼します - パッチを適用することも、何かをデプロイすることも決してありません。
- **[HYDRA-UMC-DEV-SERVER](https://github.com/JuanenRac/HYDRA-UMC-DEV-SERVER)** — 再現可能な開発ホスト（Raspberry Pi 5 / CM5）。エコシステムのソースコードを保管し、永続キューのもとで境界の明確なビルド/テストタスクを実行する。運用中の CM5 とは明確に異なる、開発専用の役割。

## 📚 ドキュメント

さらに読むには：

* [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) - コマンドラインの全オプション、HTTP ルート、エラー
* [docs/INTERLOCK_CERTIFICATE.md](docs/INTERLOCK_CERTIFICATE.md) - 署名付きインターロック証明書の内容と検証方法
* [エコシステムのセキュリティ基準](https://github.com/JuanenRac/HYDRA-UMC-DOCS/blob/main/docs/SECURITY_BASELINE.md)
* [エコシステムの脅威モデル](https://github.com/JuanenRac/HYDRA-UMC-DOCS/blob/main/docs/THREAT_MODEL.md)
* [このリポジトリの変更履歴](CHANGELOG.md)
* [このリポジトリのライセンス](LICENSE.md)

## 🤝 コントリビュートとコミュニティ

* プルリクエストの前に `HYDRA_UMC_CI=1 py -3 tools/ci_validate.py`（または `HYDRA_UMC_CI=1 python3 tools/ci_validate.py`）を実行してください。`CI_VALIDATION=PASS` と表示される必要があります。この確認に `build.sh` や `build.bat` は使わないでください。ビルドは検査ではありません。
* 8 つの README は HYDRA-UMC-DOCS の 1 つのソースから書かれます。手で編集しないでください。ソースを変更し、`tools/make_readmes.py` で書き直します。
* 実行していないことを README に書かないでください。事実であれば「シミュレーションのみ」「実機では未確認」と書きます。
* [CONTRIBUTING.md](CONTRIBUTING.md)、[行動規範](CODE_OF_CONDUCT.md)、[SECURITY.md](SECURITY.md)、[SUPPORT.md](SUPPORT.md) を参照してください。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

GPL-3.0-or-later - [LICENSE](LICENSE).
