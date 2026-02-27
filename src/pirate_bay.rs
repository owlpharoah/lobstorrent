use reqwest;
use scraper::{Html, Selector};
use crate::Torrent;

pub async fn pirate_bay(search: &str) -> Result<Vec<Torrent>, Box<dyn std::error::Error>> {
    let mut torrents = Vec::new();
    let url = format!("https://thepibay.online/search/{}/1/99/0", search);

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let response = client.get(url).send().await?.text().await?;

    let document = Html::parse_document(&response);

    let row_selector = Selector::parse("#searchResult tbody tr").unwrap();

    let title = Selector::parse("div.detName a").unwrap();
    let link = Selector::parse(r#"a[href^="magnet:"]"#).unwrap();
    let td = Selector::parse("td").unwrap();

    for row in document.select(&row_selector) {
        let cells: Vec<_> = row.select(&td).collect();

        if cells.len() >= 4 {
            let title = row
                .select(&title)
                .next()
                .map(|n| n.text().collect::<String>())
                .unwrap_or_default();
            let magnet = row
                .select(&link)
                .next()
                .and_then(|l| l.value().attr("href"))
                .unwrap_or("")
                .to_string();

            let seeders = cells[2]
                .text()
                .collect::<String>()
                .trim()
                .parse::<u32>()
                .unwrap_or(0);

            let leechers = cells[3]
                .text()
                .collect::<String>()
                .trim()
                .parse::<u32>()
                .unwrap_or(0);

            torrents.push(Torrent {
                name: title,
                link: magnet,
                seeders,
                leechers,
                source: "pirate bay".to_string(),
            });
        }
    }
    Ok(torrents)
}