# 文字数Counter Pro 🦀

Rustとegui (eframe) で作成された、高速で軽量な文字数カウントツールです。

## 主な機能
- **リアルタイム集計**: 入力と同時に「全文字数」と「空白抜き文字数」を表示。
- **出現回数検索**: 指定したキーワードが文章内にいくつあるかカウント。
- **ログ保存**: タイムスタンプ付きのファイル名で、入力内容をテキスト保存。
- **UIカスタマイズ**: ダークモード切り替え、ウィンドウ最前面固定（Always on Top）。

## 技術スタック
- **GUI**: [egui / eframe](https://github.com/emilk/egui)
- **Time**: [chrono](https://github.com/chronotope/chrono)
- **Dialog**: [rfd](https://github.com/PolyMeilex/rfd)

## 使い方
1. Rust環境をインストール。
2. `cargo run --release` で実行。
保存後、以下のコマンドで更新します。

DOS
git add README.md
git commit -m "Add README"
git push origin main
<img width="597" height="657" alt="スクリーンショット 2026-05-14 174842" src="https://github.com/user-attachments/assets/ef1ca7b3-8ca1-4e96-873a-68c46311c4bf" />
