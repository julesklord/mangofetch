use std::sync::Arc;

use crate::platforms::traits::PlatformDownloader;

pub struct PlatformRegistry {
    platforms: Vec<Arc<dyn PlatformDownloader>>,
}

impl PlatformRegistry {
    pub fn new() -> Self {
        Self {
            platforms: Vec::new(),
        }
    }

    #[cfg(feature = "platforms")]
    pub fn with_default_platforms() -> Self {
        let mut registry = Self::new();
        registry.register_default_platforms();
        registry
    }

    #[cfg(feature = "platforms")]
    pub fn register_default_platforms(&mut self) {
        use crate::platforms::*;
        self.register(Arc::new(instagram::InstagramDownloader::new()));
        self.register(Arc::new(pinterest::PinterestDownloader::new()));
        self.register(Arc::new(tiktok::TikTokDownloader::new()));
        self.register(Arc::new(twitter::TwitterDownloader::new()));
        self.register(Arc::new(twitch::TwitchClipsDownloader::new()));
        self.register(Arc::new(bluesky::BlueskyDownloader::new()));
        self.register(Arc::new(reddit::RedditDownloader::new()));
        self.register(Arc::new(youtube::YouTubeDownloader::new()));
        self.register(Arc::new(vimeo::VimeoDownloader::new()));
        self.register(Arc::new(bilibili::BilibiliDownloader::new()));
        let torrent_session = Arc::new(tokio::sync::Mutex::new(None));
        self.register(Arc::new(magnet::MagnetDownloader::new(torrent_session)));
        self.register(Arc::new(p2p::P2pDownloader::new()));
        self.register(Arc::new(generic_ytdlp::GenericYtdlpDownloader::new()));
    }

    pub fn register(&mut self, platform: Arc<dyn PlatformDownloader>) {
        self.platforms.push(platform);
    }

    pub fn find_platform(&self, url: &str) -> Option<Arc<dyn PlatformDownloader>> {
        self.platforms.iter().find(|p| p.can_handle(url)).cloned()
    }

    pub fn find_by_name(&self, name: &str) -> Option<Arc<dyn PlatformDownloader>> {
        self.platforms.iter().find(|p| p.name() == name).cloned()
    }
}

impl Default for PlatformRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(all(test, feature = "platforms"))]
mod tests {
    use super::*;

    #[test]
    fn default_registry_routes_known_and_generic_urls() {
        let registry = PlatformRegistry::with_default_platforms();

        assert_eq!(
            registry
                .find_platform("https://www.youtube.com/watch?v=aqz-KE-bpKQ")
                .map(|p| p.name().to_string()),
            Some("youtube".to_string())
        );
        assert_eq!(
            registry
                .find_platform("https://www.instagram.com/reels/C5-zS7iv7jU/")
                .map(|p| p.name().to_string()),
            Some("instagram".to_string())
        );
        assert_eq!(
            registry
                .find_platform("magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10")
                .map(|p| p.name().to_string()),
            Some("magnet".to_string())
        );
        assert_eq!(
            registry
                .find_platform("p2p:bulbasaur-ivysaur-venusaur-charmander")
                .map(|p| p.name().to_string()),
            Some("p2p".to_string())
        );
        assert_eq!(
            registry
                .find_platform("https://example.com/some/video")
                .map(|p| p.name().to_string()),
            Some("generic".to_string())
        );
    }
}
