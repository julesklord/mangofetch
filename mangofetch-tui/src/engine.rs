use anyhow::Result;
use mangofetch_core::core::dependencies::ensure_dependencies;
use mangofetch_core::core::manager::queue::{DownloadQueue, EnqueueRequest};
use mangofetch_core::core::registry::PlatformRegistry;
use std::sync::Arc;
use tokio::sync::Mutex;

#[allow(clippy::too_many_arguments)]
pub async fn enqueue_download_with_quality(
    url: &str,
    output_dir: Option<String>,
    quality: Option<String>,
    video_format: Option<String>,
    audio_format: Option<String>,
    audio_quality: Option<String>,
    registry: Arc<PlatformRegistry>,
    queue: Arc<Mutex<DownloadQueue>>,
) -> Result<()> {
    enqueue_download_with_overrides(
        url,
        output_dir,
        quality,
        None,
        video_format,
        audio_format,
        audio_quality,
        None,
        registry,
        queue,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn enqueue_download_with_overrides(
    url: &str,
    output_dir: Option<String>,
    quality: Option<String>,
    download_mode: Option<String>,
    video_format: Option<String>,
    audio_format: Option<String>,
    audio_quality: Option<String>,
    download_subtitles: Option<bool>,
    registry: Arc<PlatformRegistry>,
    queue: Arc<Mutex<DownloadQueue>>,
) -> Result<()> {
    let downloader = registry
        .find_platform(url)
        .ok_or_else(|| anyhow::anyhow!("No supported platform found for URL"))?;
    let platform_name = downloader.name().to_string();

    let output = output_dir.unwrap_or_else(|| {
        dirs::download_dir()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
            .to_string_lossy()
            .to_string()
    });

    let deps = ensure_dependencies(false, None).await?;

    let media_info = mangofetch_core::core::manager::queue::fetch_and_cache_info(
        url,
        &*downloader,
        &platform_name,
    )
    .await
    .ok();

    let id = mangofetch_core::core::manager::recovery::get_next_id();

    if let Some(ref info) = media_info {
        if info.media_type == mangofetch_core::models::media::MediaType::Playlist {
            for entry in &info.available_qualities {
                let pid = mangofetch_core::core::manager::recovery::get_next_id();
                let mut q = queue.lock().await;
                q.enqueue_request(
                    pid,
                    EnqueueRequest::new(
                        entry.url.clone(),
                        platform_name.clone(),
                        entry.label.clone(),
                        output.clone(),
                        downloader.clone(),
                    )
                    .download_mode(download_mode.clone())
                    .quality(quality.clone())
                    .video_format(video_format.clone())
                    .audio_format(audio_format.clone())
                    .audio_quality(audio_quality.clone())
                    .download_subtitles(download_subtitles)
                    .ytdlp_path(deps.ytdlp.clone()),
                );
            }
            mangofetch_core::core::manager::queue::try_start_next(queue.clone()).await;
            return Ok(());
        }
    }

    let mut q = queue.lock().await;
    q.enqueue_request(
        id,
        EnqueueRequest::new(
            url.to_string(),
            platform_name,
            media_info
                .as_ref()
                .map(|i| i.title.clone())
                .unwrap_or_else(|| url.to_string()),
            output,
            downloader,
        )
        .download_mode(download_mode)
        .quality(quality)
        .video_format(video_format)
        .audio_format(audio_format)
        .audio_quality(audio_quality)
        .download_subtitles(download_subtitles)
        .media_info(media_info)
        .ytdlp_path(deps.ytdlp),
    );

    drop(q);
    mangofetch_core::core::manager::queue::try_start_next(queue.clone()).await;
    Ok(())
}
