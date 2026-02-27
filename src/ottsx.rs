use crate::Torrent;
use littlejohn::scrapers::{create_client, scrape_1337x};


pub async fn ottsx(search: &str) -> Result<Vec<Torrent>, Box<dyn std::error::Error>> {
    let c = create_client().unwrap();
    let mut torrents = Vec::new();
    for i in 1..4 {
        if let Some(results) = scrape_1337x(&c, search, i).await {
            for r in results {
                torrents.push(Torrent {
                    name: r.name,
                    link: r.magnet,
                    seeders: r.seeders as u32,
                    leechers: r.leechers as u32,
                    source: r.source,
                })
            }
        }
    }
    Ok(torrents)
}
