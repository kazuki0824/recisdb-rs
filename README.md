recisdb
=======

![ci workflow](https://github.com/kazuki0824/recisdb-rs/actions/workflows/rust.yml/badge.svg)
[![Release](https://github.com/kazuki0824/recisdb-rs/actions/workflows/release.yml/badge.svg)](https://github.com/kazuki0824/recisdb-rs/actions/workflows/release.yml)

Rust で書かれたテレビチューナーリーダー / ARIB STD-B25 デコーダーです。  
従来の recpt1 / dvbv5-zap / b25 / arib-b25-stream-test コマンドの代替として利用できます。

Tools for reading ARIB STD-B25, and dealing with some kinds of tuner devices. Works fine on Windows and Linux, with decode-only support on macOS.
recisdb-rs and b25-sys are more convenient Rust wrapper for libaribb25. recisdb can read both Unix character device-based and BonDriver-based TV sources. 

---

## 目次

- [機能](#features)
- [対応環境と機能](#対応環境と機能)
- [インストール](#installation)
- [使い方とチャンネル指定](#usage)
- [ビルド](#build)
- [ライセンス・著者・謝辞](#licence)

## Features

- クロスプラットフォーム (BonDriver / キャラクタデバイス (chardev) / DVBv5 デバイスすべてに対応)
- Rust による実装でシングルボード向け低メモリ消費、連続録画時のエラー防止を目指す
- チャンネル名ハードコード・二重バッファなど、従来のソフトウェアの設計の問題を自分なりに修正
- ECM/EMM ロギング・デバッグ機能

## Description

- recisdb-rs: reads a bitstream from both character devices and BonDriver
- b25-sys: a wrapper for libaribb25 written in Rust

## 対応環境と機能

以下は **現在のソース** の実装と [CI 設定](.github/workflows/rust.yml) に基づく一覧です。リリース済みバイナリの構成は版によって異なります。CI のビルド・テストは実機での受信確認を意味しません。実機確認の有無をこの表から推測しないでください。

| OS | チューナー入力の実装 | CI のビルド・テスト対象 | 実機確認 |
| --- | --- | --- | --- |
| Linux | chardev、DVBv5（`dvb` feature が必要） | x86_64、arm64、`dvb` 有効 | チューナー・ドライバごとに異なる。CI では確認しない |
| Windows | BonDriver（実験的） | MSVC x86_64 / x86 / arm64、MSYS2 MINGW64 x86_64、CLANG64 x86_64、CLANGARM64 arm64 | 限定的。すべての BonDriver や機種での動作は未確認 |
| macOS | なし（ファイルのデコードのみ） | macos-15、decode-only と PCSC リンクも確認 | チューナー入力は非対応 |

Windows の CI は上記のほか、UCRT64 および MSYS2 なしの GNU を非サポートの互換性確認として実行します。macOS CI のアーキテクチャはランナーの構成を参照してください。

| コマンド | Linux | Windows | macOS | 概要 |
| --- | --- | --- | --- | --- |
| `checksignal` | 実装 | 実装 | 非対応 | 選局して信号レベルを表示 |
| `tune` | 実装 | 実装 | 非対応 | 選局して TS を出力 |
| `decode` | 実装 | 実装 | 実装 | TS の ARIB STD-B25 デコード |
| `enumerate` | 非対応 | 実装 | 非対応 | 指定した BonDriver のチャンネル空間を列挙 |

`checksignal` の Windows 実装は BonDriver の `GetSignalLevel()` を使用します。値の意味・動作は BonDriver に依存します。CI は実機や BonDriver による受信を保証しません。

| 入力・方式 | Linux chardev | Linux DVBv5 | Windows BonDriver | macOS |
| --- | --- | --- | --- | --- |
| ISDB-T / ISDB-S | 実装 | 実装（`dvb`） | 実装（BonDriver の空間・チャンネル番号） | 非対応 |
| ISDB-C / J.83 Annex B | 実装（対応ドライバが必要） | 非対応 | BonDriver 側で対応する場合に空間・チャンネル番号を指定 | 非対応 |
| TS ファイル / 標準入力のデコード | 実装 | 実装 | 実装 | 実装 |

表の「実装」はコード上の対応を表し、すべての機種・放送・組み合わせでの動作確認を意味しません。

### Cargo features

| feature | 既定 | 内容 |
| --- | --- | --- |
| `bg-runtime` | 有効 | bindgen の libclang 動的ロード |
| `prioritized_card_reader` | 有効 | カードリーダー指定に対応 |
| `dvb` | 無効 | Linux DVBv5 入力を追加 |
| `bg-static` | 無効 | bindgen の libclang 静的リンク |
| `crypto` | 無効 | キー指定による暗号処理を有効化。既定の `prioritized_card_reader` と併用不可 |

`crypto` を使う場合は `--no-default-features --features bg-runtime,crypto` のように既定 feature を無効化します。`dvb` も必要なら追加してください。`--key0` / `--key1` は両方指定します。

## Installation

[Releases](https://github.com/kazuki0824/recisdb-rs/releases) から使用する OS・CPU に合うファイルを取得してください。リリースごとに添付ファイルが異なるため、対象ページでファイル名と対応環境を確認してください。1.3.2 は 1.3.1 の公開失敗を解消したリリースです。

- Linux: Ubuntu 20.04 ベースでビルドした amd64 / arm64 の Debian パッケージ。DVB 対応を含みます。
- Windows: MSVC 向け実行ファイル。使用する Windows の CPU アーキテクチャと BonDriver DLL のビット数を合わせてください。
- macOS: Apple silicon (arm64) 向けの decode-only 実行ファイル。
- RPM パッケージは現時点で提供していません。

Debian / Ubuntu ではダウンロードしたファイル名を指定してインストールします。

```bash
# ダウンロードした .deb のファイル名を指定
sudo apt install ./recisdb_*.deb
```

Windows は実行ファイルを任意のフォルダに配置し、macOS は実行権限を付けて使用します。通常のカードを使用したデコードには対応するカードリーダーとカードが必要です。Linux では PC/SC サービスの設定とデバイスのアクセス権も確認してください。

---

## Usage

### General

recisdb には、プラットフォームに応じて次のサブコマンドがあります。

- Linux: `checksignal`, `tune`, `decode`
- Windows: `checksignal`, `tune`, `decode`, `enumerate`
- macOS: `decode`

`recisdb checksignal` : チャンネルを選局し、信号レベル (dB) を確認します。
```bash
recisdb checksignal [OPTIONS] --device <CANONICAL_PATH> --channel <CHANNEL>
```  

`recisdb tune` : チャンネルを選局し、指定された出力先に受信した TS データを書き出します。
```bash
recisdb tune [OPTIONS] --device <CANONICAL_PATH> --channel <CHANNEL> <OUTPUT>
```
> [!NOTE]  
> **v1.1.0 から `--no-simd` オプションが追加されました。**  
> decode 時に SIGILL が発生する場合、AVX2 命令がご使用の CPU に実装されていないことが考えられます。
> その際はこのオプションを使用することで問題を回避できます。

> [!NOTE]  
> **v1.2.0 から `-e` / `--exit-on-card-error` オプションが追加されました。**  
> B-CAS カードの抜き取りなどの理由でデコーダーがエラーを返した場合、プログラムを終了します。  
> 逆にデフォルトでは、プログラムを終了せずにデコーダーなしで処理を続行します。

> [!IMPORTANT]  
> **v1.2.4 で、長年の課題だった [#110](https://github.com/kazuki0824/recisdb-rs/issues/110) の CS で大量にパケットがドロップする問題が解決されました！**  
> CS のリアルタイム視聴や録画でも、パケットドロップなく安定してご利用いただけます。  
> もしまだ問題が発生している場合には、[Issues](https://github.com/kazuki0824/recisdb-rs/issues) にてご報告いただけると幸いです。

`recisdb decode` : 指定された入力ファイルを ARIB STD-B25 に基づきデコードし、指定された出力先に TS データを書き出します。  
```bash
recisdb decode [OPTIONS] --input <file> <OUTPUT>
```

`recisdb enumerate`（Windows）: BonDriver の指定した空間のチャンネルを列挙します。

```powershell
recisdb.exe enumerate --device .\BonDriver_mirakc.dll --space 0
```

詳しいオプションは `recisdb --help` / `recisdb <SUBCOMMAND> --help` を参照してください。

### Channel

`-c` または `--channel` でのチャンネル指定フォーマットは下記の通りです。  
**recpt1 のチャンネル指定フォーマットとは微妙に異なるため注意してください。**

- `-c T27` (地上波: 27ch)
  - recpt1 では単に 27 と指定するが、recisdb では T27 と指定する
- `-c T60` (地上波: 60ch)
  - 通常地上波の物理チャンネルは 52ch までだが、CATV のコミュニティチャンネルでは 62ch まで使われていることがある
- `-c C30` (CATV: 30ch)
  - ISDB-T の CATV チャンネルでは C を付ける
- `-c BS1_0` (BS: BS01/TS0)
  - BS01_0 と BS1_0 の両方のフォーマットに対応
- `-c BS03 --tsid 16433` (BS: BS03/TS1 (TSID = 0x4031))
  - BS ではスロット (相対 TS 番号) の代わりに TSID を指定して選局することも可能
  - この例では明示的に BS03 (トランスポンダ) の中から TSID = 0x4031 を持つ TS (NHK BSプレミアム) を選局している
- `-c BS23_3` (BS: BS23/TS3)
- `-c CS02` (CS: ND02)
  - CS2 と CS02 の両方のフォーマットに対応
- `-c CS24` (CS: ND24)
- `-c ISDBC-C51` (ISDB-C: CATV C51)
- `-c ISDBC-4` / `-c ISDBC-20` (ISDB-C: VHF 4ch / UHF 20ch)
- `-c ISDBC-C52_1` (ISDB-C: CATV C52/TS1)
  - 末尾の `_n` は、1 つの搬送波に多重された TS (TSMF) のうち、どの TS を受信するかを BS と同じく 0 から数えた番号 (0〜14) で指定する。省略すると TS0
  - TSMF を使わない搬送波は TS0 だけで、1 以上を指定すると選局に失敗する
  - `ISDBC-` の後には、CATV の `C13` 〜 `C63`、VHF の `1` 〜 `12`、UHF の `13` 〜 `62` を指定可能
- `-c J83B-H001` / `-c J83B-159250` (J.83 Annex B: スカパー！プレミアムサービス光の H001 / 159.25MHz)
  - `J83B-` の後には、3 桁の `H001` 〜 `H105` を指定するか、中心周波数を kHz で指定する (H001 は 93.25MHz、以降 6.5MHz 刻みで H105 は 769.25MHz)
  - 地域によって 6.5MHz 刻みからずれた周波数 (272.75MHz や 374.95MHz など) で送られている搬送波は、`J83B-374950` のように中心周波数で指定する
  - H011〜H012 は +1MHz、H026〜H028 は +4MHz ずれた周波数で送られている地域があり、その場合は周波数で指定する

> [!IMPORTANT]  
> **ISDB-C (トランスモジュレーション方式 CATV) / J.83 Annex B の選局には、Linux のキャラクタデバイスと、ISDB-C 対応版の [tsukumijima/px4_drv](https://github.com/tsukumijima/px4_drv) が必要です。**  
> `--tsid` は ISDB-C / J.83 Annex B では指定できません。  
> DVBv5 デバイスでの選局は非対応です。Windows では BonDriver の空間-チャンネル (例: `3-50`) で指定してください。  
> C-CAS でスクランブルされたチャンネルは、C-CAS カードを挿したカードリーダーを `--card` で指定すると解除できます。  
> `C30` などの指定は、引き続き地デジのパススルー (ISDB-T) 用です。

> [!NOTE]  
> **接続/認識されているチューナーデバイスの確認やチャンネルスキャンには、recisdb をチューナーコマンドとして利用する [ISDBScanner](https://github.com/tsukumijima/ISDBScanner) が便利です。**  
> 受信可能な日本のテレビチャンネル (ISDB-T/ISDB-S) を全自動でスキャンし、スキャン結果を EDCB (EDCB-Wine)・Mirakurun・mirakc の各設定ファイルや JSON 形式で出力できます。

### Linux

Linux では、キャラクタデバイス (chardev) または DVBv5 デバイスを指定して選局します。

> [!NOTE]  
> **DVB デバイスのサポートは v1.2.0 から追加されたものです。**  
> v1.1.0 以前のバージョンでは、DVB デバイスを操作することはできません。

> [!WARNING]  
> **DVB 版ドライバ利用時のみ、BS の選局にはスロット番号 (相対 TS 番号) ではなく、recisdb 本体にハードコードされた各スロットと TSID の対照表が利用されます。**  
> DVB 版ドライバでは DVBv5 API の仕様上、BS のみ選局時に TSID を明示的に指定する必要があります。しかし DVB 版ドライバではチューナーが持つ TMCC 情報へのアクセス手段がないため、選局に必要な TSID を相対 TS 番号から算出することができません。   
> このため、**もし今後 BS の帯域再編が行われた場合、帯域再編後も DVB 版ドライバで BS を受信するには、`--tsid` で TSID を明示的に指定するか、recisdb 自体を新バージョンへ更新する必要があります。**

> [!WARNING]  
> **chardev 版ドライバで `--tsid` オプションの指定に対応しているのは [tsukumijima/px4_drv](https://github.com/tsukumijima/px4_drv) v0.4.0 以降のみです。**  
> これ以外の chardev 版ドライバ ([pt3_drv](https://github.com/m-tsudo/pt3) など) では `--tsid` 指定は動作しないものと思われます。  
> DVB 版ドライバはすべて `--tsid` オプションの指定に対応しています。

#### Examples

```bash
# キャラクタデバイスをオープンし、地上波 18ch を選局し、信号レベル (dB) を確認
recisdb checksignal --device /dev/px4video2 --channel T18

# DVB デバイス (/dev/dvb/adapter1/frontend0) をオープンし、地上波 27ch を選局し、スクランブル解除せずに /tmp/recorded.m2ts に保存
recisdb tune --device /dev/dvb/adapter1/frontend0 -c T27 --no-decode /tmp/recorded.m2ts

# キャラクタデバイスをオープンし、CATV (ISDB-T) 30ch を選局し、30 秒間の録画データを recorded.m2ts に保存
recisdb tune --device /dev/px4video3 --channel C30 --time 30 recorded.m2ts

# キャラクタデバイスをオープンし、ISDB-C の CATV C52 の TSMF の TS1 を選局し、スクランブル解除せずに保存
recisdb tune --device /dev/pxmlt5video0 --channel ISDBC-C52_1 --no-decode --time 30 recorded.m2ts

# キャラクタデバイスをオープンし、BS03 の相対 TS 番号 1 を選局し、パイプ渡しで ffplay で再生
recisdb tune --device /dev/px4video0 --channel BS3_1 - | ffplay -i -

# DVB デバイス (/dev/dvb/adapter0/frontend0) をオープンし、BS03 の相対 TS 番号 1 を選局し (LNB 給電あり: 15V)、20 秒間の録画データを recorded.m2ts に保存
recisdb tune --device /dev/dvb/adapter0/frontend0 -c BS03_1 --lnb 15v --time 20 recorded.m2ts

# 略記法で DVB デバイス (/dev/dvb/adapter2/frontend0) をオープンし、BS03 (TSID = 0x4031) を選局し、スクランブル解除せずに sudo tee で /root/recorded.m2ts に保存
recisdb tune --device "2|0" -c BS3 --tsid 0x4031 --no-decode - | sudo tee /root/recorded.m2ts > /dev/null

# キャラクタデバイスをオープンし、CS04 を選局し、スクランブル解除せずに /tmp/recorded.m2ts に保存
recisdb tune --device /dev/px4video5 -c CS04 --no-decode /tmp/recorded.m2ts

# スクランブル解除されていない $HOME/scrambled.m2ts をNULL パケットの除去を行わずにスクランブル解除し、descrambled.m2ts に保存
recisdb decode -i $HOME/scrambled.m2ts --no-strip ./descrambled.m2ts
```

### Windows

Windows では、BonDriver のファイルパスと、BonDriver 上のチャンネル空間番号 / チャンネル通し番号を指定して選局します。  
**BonDriver インターフェイスの技術的制約により、Linux 版とはチャンネル指定方法が異なるため注意してください。**

- チャンネル: `<ChannelSpace>-<Channel>` のフォーマット (例: `1-12`) で指定
- デバイス: BonDriver (.dll) へのファイルパスを指定

> [!WARNING]  
> **Windows (BonDriver) 対応は実験的なものであり、動作検証はあまり行われていません。**  
> **このため、一部の BonDriver やチューナーでは正常に動作しない可能性があります。**  
> `checksignal` は BonDriver の `GetSignalLevel()` を使用します。

#### Examples

```powershell
# BonDriver_mirakc.dll をオープンし、チャンネル空間番号:0 / チャンネル通し番号:8 を選局し、録画データを recorded.m2ts に保存
recisdb.exe tune --device .\BonDriver_mirakc.dll -c 0-8 -t 20 recorded.m2ts

# スクランブル解除されていない $env:USERPROFILE\Desktop\scrambled.m2ts をスクランブル解除し、descrambled.m2ts に保存
recisdb.exe decode -i $env:USERPROFILE\Desktop\scrambled.m2ts .\descrambled.m2ts
```

---

## Build

recisdb をビルドするには Rust が必要です。  
Rust がインストールされていない場合は、[Rustup](https://www.rust-lang.org/ja/tools/install) をインストールしてください。

### Ubuntu / Debian

> [!NOTE]  
> 以下のコマンドは Ubuntu 22.04 でのインストール方法です。

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

上記のコマンドで Rustup をインストールできます。  
Rustup をインストールするだけで、Rust とビルドに必要なツールチェーンが同時にインストールされます。

```bash
# リポジトリを submodule を含めて clone
git clone --recursive https://github.com/kazuki0824/recisdb-rs.git
cd recisdb-rs

# 依存パッケージをインストール
sudo apt install -y build-essential libclang-dev cmake libdvbv5-dev libpcsclite-dev libudev-dev pkg-config

# ビルド
## -F dvb を指定すると libdvbv5 経由での DVB デバイスの操作がサポートされる
cargo build -F dvb --release

# インストール
sudo cp -a target/release/recisdb /usr/local/bin

# または、cargo install でインストール
cargo install -F dvb --path recisdb-rs
```

Rust をインストールしたら、上記のコマンドで recisdb をビルドできます。  
ビルドした recisdb は、`target/release/recisdb` に生成されます。

`cargo install` を使うと、パスの通った場所へ実行ファイルを自動的に配置できます。

> [!IMPORTANT]  
> `cargo build` を実行する際、`-F dvb` を指定すると libdvbv5 経由での DVB デバイスの操作がサポートされます。  
> `-F dvb` を指定してビルドした場合、動作には別途 `libdvbv5-0` パッケージが必要になります。

### macOS (decode only)

macOS では `decode` サブコマンドのみ利用できます。
macOS SDK に標準搭載されている `PCSC.framework` を使用するため、Homebrew の `pcsc-lite`、`pkg-config`、
`PKG_CONFIG_PATH` は必要ありません。Xcode Command Line Tools と Rust、CMake 3.15 以上を用意してください。

```bash
cargo build -p recisdb --release

target/release/recisdb decode -i scrambled.m2ts descrambled.m2ts
```

### Windows (MSVC)

Visual Studio Build Tools の「C++ によるデスクトップ開発」（対象アーキテクチャのコンパイラ・Windows SDK を含む）、LLVM/Clang（libclang を含む）、CMake、Git、[Rustup](https://www.rust-lang.org/ja/tools/install) の stable MSVC ツールチェーンを用意します。各ツールが PATH から利用できる PowerShell で実行してください。以下は x86_64 の例です。

```powershell
git clone --recursive https://github.com/kazuki0824/recisdb-rs.git
cd recisdb-rs
rustup target add x86_64-pc-windows-msvc
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --workspace --release --target x86_64-pc-windows-msvc
cargo test --workspace --target x86_64-pc-windows-msvc
```

実行ファイルは `target/x86_64-pc-windows-msvc/release/recisdb.exe` です。CI では `i686-pc-windows-msvc` と `aarch64-pc-windows-msvc` も対象です。各ターゲットの Rust 標準ライブラリと対応する MSVC ツールを用意してください。

### Windows (MSYS2 MinGW)

[MSYS2](https://www.msys2.org/) をインストールして更新し、**MINGW64** シェルを開きます。Rustup の stable ツールチェーンをインストールし、`cargo` と `rustup` が PATH にあることを確認します。以下は CI の MINGW64 / x86_64 GNU 構成に対応する例です。

```bash
pacman -S --needed git mingw-w64-x86_64-toolchain mingw-w64-x86_64-clang mingw-w64-x86_64-cmake ninja
rustup target add x86_64-pc-windows-gnu
git clone --recursive https://github.com/kazuki0824/recisdb-rs.git
cd recisdb-rs
cargo build --workspace --release --target x86_64-pc-windows-gnu
cargo test --workspace --target x86_64-pc-windows-gnu
```

実行ファイルは `target/x86_64-pc-windows-gnu/release/recisdb.exe` です。実行時に必要な MinGW の DLL も利用可能にしてください。CI は CLANG64 / CLANGARM64 の gnullvm ターゲットも検査しています。これらの環境のパッケージや `RUSTFLAGS` は [CI 設定](.github/workflows/rust.yml) を参照してください。UCRT64 と MSYS2 なしの GNU は互換性確認のみです。

---

## Licence

[GPL v3](https://github.com/kazuki0824/recisdb-rs/blob/master/LICENSE)

## Author

[maleicacid](https://github.com/kazuki0824)

## Special thanks

このアプリケーションは [px4_drv](https://github.com/nns779/px4_drv) を参考にして実装されています。  
また [libaribb25](https://github.com/tsukumijima/libaribb25) のラッパー実装を含んでいます。

This application has been implemented with reference to [px4_drv](https://github.com/nns779/px4_drv).  
It also contains a wrapper implementation of [libaribb25](https://github.com/tsukumijima/libaribb25).
