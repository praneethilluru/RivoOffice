# RivoOffice で描いたアイコン

RivoOffice のために描いた SVG（著作権はRivo。RivoOffice のソースと同じ AGPL-3.0-only）。Material Symbols（`../material/`）にない図だけを、ここに置く。

- `border-*.svg`：罫線の線の種類の見本（xlsx のツールバー > 枠線 > 線の種類）。BorderLine の 13 種類に 1 つずつ。
- `comma-style.svg`：表計算画面のツールバーの「桁区切りスタイル」（#242。文字の「,」では小さいとの要望で、丸い点に曲がった尾の付いたカンマを枠いっぱいに描いた）。
- `merge-center.svg`・`merge-across.svg`・`unmerge.svg`：セルを結合のメニューの項目。

アプリへの埋め込みは `build.rs` が自動で行う。名前は `rivo/<ファイル名>`（`Material("rivo/border-thin")`、メニュー項目は `.icon("rivo/border-thin")`）。
- `ai-sparkle.svg`：AIアシスタントのタイトル行のボタン（#229。大小 2 つの 4 点の星を紫系のグラデーションで塗る。単色の部品では描けないので、色つきの画像として出す）。
