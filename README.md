<p align="center">
  <br>
  <img src="https://img.shields.io/badge/language-rust-orange?style=flat-square&logo=rust">
  <a href="https://github.com/op3kay/lobstorrent/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square"></a>
  <a href="http://makeapullrequest.com"><img src="https://img.shields.io/badge/PRs-welcome-brightgreen?style=flat-square"></a>
  <a href="#linux"><img src="https://img.shields.io/badge/os-linux-brightgreen?style=flat-square"></a>
  <br>
</p>

<h1 align="center">🦞 lobstorrent</h1>

<h3 align="center">
A terminal UI for finding blazing-fast torrents. Aggregates results from multiple sources all from the comfort of your terminal.
</h3>

<p align="center">
  <img src="https://img.shields.io/badge/built%20with-ratatui-purple?style=flat-square">
  <img src="https://img.shields.io/badge/runtime-tokio-blue?style=flat-square">
</p>

---

## Table of Contents

- [Features](#features)
- [Install](#install)
- [Usage](#usage)
- [Contributing](#contributing)
- [Disclaimer](#disclaimer)
- [License](#license)

## Features

- **Multi-source search** — aggregates results from The Pirate Bay and 1337x simultaneously
- **Async** — powered by Tokio
- **One-key open** — press Enter to open a magnet link in your default torrent client
- **Lightweight** — single static binary, no runtime dependencies beyond a torrent client

## Install

Make sure you have [Rust](https://rustup.rs/) (1.75+) installed.

```sh

  git clone https://github.com/op3kay/lobstorrent.git
  cd lobstorrent
  cargo build --release
  sudo cp target/release/lobstorrent /usr/local/bin/

```

## Usage

```sh
lobstorrent
```
That's it. A full-screen TUI will launch. Type your search query and press **Enter**.

## Contributing

Contributions are welcome!
Here are some ideas: 
- Add more torrent sources (LimeTorrent, RARBG mirrors, etc.)
- MacOS / Windows support for opening links
- Sorting by seeders/leechers/name
- Configurable keybindings
- Clipboard support (copy magnet link)

## Disclaimer

> **lobstorrent** is intended for **educational and research purposes only**. The developers do not condone or encourage piracy or any illegal activity. Users are solely responsible for how they use this tool. Always respect copyright laws in your jurisdiction.

## License

This project is licensed under the [MIT License](LICENSE).

---

<p align="center">
  Made with 🦀 and ❤️
</p>
