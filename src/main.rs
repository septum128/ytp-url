use reqwest::Client;
use serde::Deserialize;
use std::env;
use std::fs;

#[derive(Deserialize)]
struct PlaylistResponse {
    items: Vec<PlaylistItem>,
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct PlaylistItem {
    snippet: Snippet,
}

#[derive(Deserialize)]
struct Snippet {
    #[serde(rename = "resourceId")]
    resource_id: ResourceId,
    title: String,
}

#[derive(Deserialize)]
struct ResourceId {
    #[serde(rename = "videoId")]
    video_id: String,
}

async fn get_playlist_videos(
    client: &Client,
    playlist_id: &str,
    api_key: &str,
) -> Result<Vec<(String, String)>, reqwest::Error> {
    let mut videos = Vec::new();
    let mut next_page_token: Option<String> = None;

    loop {
        let mut url = format!(
            "https://www.googleapis.com/youtube/v3/playlistItems\
             ?part=snippet&playlistId={}&maxResults=50&key={}",
            playlist_id, api_key
        );

        if let Some(token) = &next_page_token {
            url.push_str(&format!("&pageToken={}", token));
        }

        let response: PlaylistResponse = client.get(&url).send().await?.json().await?;

        for item in &response.items {
            let video_id = &item.snippet.resource_id.video_id;
            videos.push((
                item.snippet.title.clone(),
                format!("https://www.youtube.com/watch?v={}", video_id),
            ));
        }

        match response.next_page_token {
            Some(token) => next_page_token = Some(token),
            None => break,
        }
    }

    Ok(videos)
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 || args.len() > 4 {
        eprintln!("使い方: {} <playlist_id> <api_key> [output_file]", args[0]);
        std::process::exit(1);
    }
    let playlist_id = &args[1];
    let api_key = &args[2];
    let output_path = if args.len() == 4 {
        args[3].clone()
    } else {
        format!("{}.txt", playlist_id)
    };

    let client = Client::new();

    match get_playlist_videos(&client, playlist_id, api_key).await {
        Ok(videos) => {
            let content = videos
                .iter()
                .map(|(title, url)| format!("{}\t{}", title, url))
                .collect::<Vec<_>>()
                .join("\n");
            if let Err(e) = fs::write(&output_path, content) {
                eprintln!("ファイル書き込みエラー: {}", e);
            } else {
                println!("合計 {} 件の動画を {} に保存しました", videos.len(), output_path);
            }
        }
        Err(e) => eprintln!("エラー: {}", e),
    }
}
