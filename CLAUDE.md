# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build          # compile
cargo run            # build and run
cargo clippy         # lint
cargo fmt            # format
cargo test           # run tests
```

## Architecture

Single-binary Rust CLI (`src/main.rs`) that fetches all video URLs from a YouTube playlist using the YouTube Data API v3.

**Flow:**
1. `main()` sets a hardcoded `api_key` and `playlist_id`, then calls `get_playlist_videos()`
2. `get_playlist_videos()` paginates through the YouTube `playlistItems` endpoint (50 items/page), following `nextPageToken` until exhausted
3. Each video URL (`https://www.youtube.com/watch?v={videoId}`) is printed and collected into a `Vec<String>`

**Key types:** `PlaylistResponse` → `PlaylistItem` → `Snippet` → `ResourceId` — these mirror the YouTube API JSON response structure.

**Note:** `api_key` and `playlist_id` are currently hardcoded in `main()` and must be changed before running. The `Client` type used is `reqwest::Client` but the import is missing — this is a known compile error in the current state.
