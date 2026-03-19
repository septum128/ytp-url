# get-youtube-playlist-url

YouTube プレイリストに含まれる動画のタイトルと URL を取得し、テキストファイルに出力する CLI ツールです。

## 機能

- YouTube Data API v3 を使用してプレイリストの全動画を取得
- 50件ずつページネーションし、件数に関わらず全件取得
- タイトルと URL をタブ区切りで1行1動画としてファイルに出力

## 出力形式（TAB区切り）

```
動画タイトル1	https://www.youtube.com/watch?v=xxxxx
動画タイトル2	https://www.youtube.com/watch?v=yyyyy
```

## 必要なもの

- [YouTube Data API v3](https://console.cloud.google.com/) の API キー

## インストール

```bash
cargo build --release
sudo cp target/release/get-youtube-playlist-url /usr/local/bin/
```

## 使い方

```bash
get-youtube-playlist-url <playlist_id> <api_key> [output_file]
```

| 引数 | 必須 | 説明 |
|------|------|------|
| `playlist_id` | ✓ | YouTube プレイリスト ID（URL の `list=` 以降の値） |
| `api_key` | ✓ | YouTube Data API v3 のキー |
| `output_file` | | 出力ファイル名（省略時は `<playlist_id>.txt`） |

### 例

```bash
# PLxxxxxx.txt に保存
get-youtube-playlist-url PLxxxxxx YOUR_API_KEY

# ファイル名を指定して保存
get-youtube-playlist-url PLxxxxxx YOUR_API_KEY my_playlist.txt
```