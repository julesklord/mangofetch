# 📡 P2P File Sharing

MangoFetch includes a **P2P Relay** transfer mode (`p2p:<word>-<word>-<word>-<word>`) built on async Tokio TCP streams so two instances can transfer files using a short share code.

## 🚀 Sending a File

Use the `send` subcommand:

```bash
mangofetch send path/to/your/file.zip
```

### What Happens Next
1. MangoFetch connects to the configured relay (default `relay.tonho.wtf:9009`, overridable with `MANGOFETCH_RELAY`).
2. It generates a 4-word **share code** (prefixed with `p2p:`, e.g. `p2p:bulbasaur-ivysaur-venusaur-charmander`).
3. Share that `p2p:...` code with your recipient while `send` remains active.

---

## 📥 Receiving a File

The recipient runs `download` with the full `p2p:` code:

```bash
mangofetch download p2p:bulbasaur-ivysaur-venusaur-charmander --yes
```

`PlatformRegistry` matches valid 4-word `p2p:` codes automatically, connects to the relay, and streams chunks directly to the output directory.

---

## ⚙️ Relay Configuration

By default, MangoFetch uses `relay.tonho.wtf:9009`. To point both sender and receiver at a self-hosted or local relay instance:

```bash
export MANGOFETCH_RELAY="your-relay.example.com:9009"
mangofetch send path/to/file.zip
```

---

## ⚡ Streaming Architecture

* Transfers stream in 64 KB chunks over `tokio::net::TcpStream`.
* Supports cancellation tokens cleanly via the shared download queue manager.
