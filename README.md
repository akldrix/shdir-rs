
# shdir

### Simple. Fast. Local file sharing

**shdir** is a lightweight, self-hosted application for transferring files between your computer and mobile devices over a local network.

No cloud storage, accounts, or third-party file-sharing services are required. Start the server, scan the QR code displayed in the terminal, and open the generated address in a browser.

The same server also includes **shmsg**, a lightweight messaging system for creating separate chats and exchanging text messages. Use the navigation menu to switch between file sharing and messaging.

---

## Features

### File sharing

- **QR Code Access** — displays a QR code containing the local server address.
- **Two-Way File Transfer** — download files from the shared computer and upload files from a browser.
- **Directory Browsing** — navigate through the shared directory and its subdirectories.
- **ZIP Downloads** — download directories as ZIP archives.
- **Media Preview** — open supported images and play supported video formats in the browser.
- **Upload Control** — disable uploads with a command-line option.
- **No Client Installation** — access the application through a standard web browser.

### Messaging with shmsg

- **Multi-Chat Messaging** — create separate chats with independent message histories.
- **Chat Management** — create, open, and delete chats.
- **Message Management** — send, edit, and delete messages.
- **Clipboard Integration** — copy message contents to the clipboard.

### Server and security

- **Local Network Access** — connect devices on the same Wi-Fi or LAN.
- **Optional Authentication** — protect the application with a generated or custom access code.
- **HTTPS Support** — optionally use a temporary self-signed TLS certificate.
- **SQLite Storage** — persist chats and messages in a local SQLite database.
- **Embedded Web Assets** — HTML templates and static assets are embedded into the executable with `rust-embed`, so the executable does not need separate `templates/` or `static/` directories at runtime.

---

## Preview

<p align="center">
  <img src="docs/screenshots/main.png" width="700" alt="shdir file manager">
</p>

<p align="center">
  <img src="docs/screenshots/login.png" width="700" alt="shdir authentication">
</p>

<p align="center">
  <img src="docs/screenshots/cli.png" width="700" alt="shdir command-line interface">
</p>

<p align="center">
  <img src="docs/screenshots/chats.png" width="700" alt="shmsg chats">
</p>

<p align="center">
  <img src="docs/screenshots/messages.png" width="700" alt="shmsg messages">
</p>

<p align="center">
  <img src="docs/screenshots/mobile.png" width="300" alt="shdir mobile interface">
</p>

---

## Requirements

- Rust 1.85 or newer (Rust Edition 2024; a newer compiler may be required by the selected dependency versions).
- A computer and a mobile device connected to the same local network for cross-device access.
- A modern web browser.

The server listens on port `8000` by default. It is intended for use on a trusted local network. Access from other devices can also depend on the host firewall and Wi-Fi network isolation settings.

---

## Installation

### Build from source

Clone the repository:

```bash
git clone https://github.com/akldrix/shdir-rs
cd shdir-rs
```

Build the optimized executable:

```bash
cargo build --release
```

The executable is created at:

- **Linux / macOS:** `target/release/shdir`
- **Windows:** `target\release\shdir.exe`

Run it from the project directory:

```bash
./target/release/shdir
```

On Windows, run `target\release\shdir.exe` from PowerShell or Command Prompt.

### Install locally with Cargo

You can install the executable into Cargo's binary directory:

```bash
cargo install --path . --locked
```

After installation, make sure Cargo's binary directory is in your `PATH`, then run:

```bash
shdir
```

> A published crates.io package or prebuilt release binary should only be used when an official release is available. Until then, build from this repository.

---

## Quick Start

Start shdir in the directory you want to share:

```bash
shdir
```

Or run the executable directly after building:

```bash
./target/release/shdir
```

The terminal displays information similar to:

```text
Sharing Directory: /home/user/Downloads

Copy Link: http://192.168.1.100:8000/

[QR CODE]

Server is running. Press Ctrl + C to stop...
```

The exact output and address depend on your network configuration.

### Connect from your phone

1. Connect your phone and computer to the same Wi-Fi network.
2. Scan the QR code displayed in the terminal.
3. Open the generated address in your browser.
4. Browse, download, or upload files.

No mobile application or additional client software is required.

---

## Messaging with shmsg

shmsg is a browser-based messaging system organized into separate chats.

### Create a chat

1. Open **To shmsg** in the navigation menu or go to `/chat`.
2. Enter a name for the new chat.
3. Select **Create new chat**.
4. Open the chat from the list.

Each chat has its own message history.

### Send and manage messages

Open a chat, enter text in the message field, and select **Send the message**. Existing messages can be copied, edited, or deleted.

### Delete a chat

Use **Delete this chat** inside an opened conversation. Deleting a chat also removes its associated messages.

### Switch between applications

Use the navigation menu to switch between:

- **To shdir** — file sharing and directory browsing.
- **To shmsg** — chat selection and messaging.

Both applications run on the same server and use the same browser session.

---

## Command-Line Options

| Option | Short | Description |
| --- | --- | --- |
| `--dir <PATH>` | `-d <PATH>` | Directory to share. Defaults to the current working directory. |
| `--auth` | `-a` | Enable authentication with a randomly generated six-digit access code. |
| `--code <CODE>` | `-c <CODE>` | Set a custom access code. Automatically enables authentication. |
| `--https` | — | Enable HTTPS with a temporary self-signed TLS certificate. |
| `--no-upload` | `-u` | Disable file uploads. |
| `--port <PORT>` | `-p <PORT>` | Set the server port. Defaults to `8000`. |
| `--help` | `-h` | Display command-line help. |

### Examples

**Share a specific directory**

```bash
shdir --dir ~/Downloads
```

**Enable authentication**

```bash
shdir --auth
```

A randomly generated six-digit access code is displayed in the terminal.

**Set a custom access code**

```bash
shdir --code YOUR_ACCESS_CODE
```

Using `--code` automatically enables authentication; `--auth` is not required.

**Enable HTTPS**

```bash
shdir --https
```

**Disable uploads**

```bash
shdir --no-upload
```

**Use a custom port**

```bash
shdir --port 9000
```

**Combine options**

```bash
shdir --dir ~/Downloads --auth --https --port 9000
```

When running through Cargo, place application arguments after `--`:

```bash
cargo run --release -- --dir ~/Downloads --auth
```

---

## How It Works

shdir is a native Rust application. It runs an asynchronous HTTP server and serves the browser interface and file operations from one process.

### 1. Local address and QR code

The application detects a local network address, constructs the server URL using the selected protocol and port, and renders a QR code in the terminal. Scan it to open the server from another device.

### 2. Directory browsing and downloads

The browser interface lists directories and files under the selected shared directory. Directory navigation and file access are handled by the Rust server. Paths are resolved and checked against the configured shared directory to prevent access outside it.

### 3. File uploads

When uploads are enabled, a browser can send files to the currently opened directory. Use `--no-upload` to disable the upload feature.

### 4. ZIP downloads

Directories can be downloaded as ZIP archives. Archive generation is performed by the server and the result is streamed back to the browser.

### 5. Media preview

Supported media files can be opened in the browser for preview or playback, depending on the browser and the file format.

### 6. Authentication

Authentication is optional. With `--auth`, shdir generates a six-digit access code; with `--code`, it uses the supplied code. The code is entered on the login page, and the browser receives an HTTP-only cookie used for subsequent authorization checks.

Authentication uses one shared access code. It does not provide individual user accounts or per-user permissions.

### 7. Messaging and database

shmsg stores chats and messages in SQLite. A chat can contain multiple messages; messages are associated with their parent chat. SQLx is used for database access, and the database schema is managed through migrations.

### 8. Embedded web resources

HTML templates and static assets are embedded into the executable at compile time. The application uses `rust-embed` to load templates and serve CSS, JavaScript, and other static files without depending on external `templates/` or `static/` directories at runtime.

The SQLite database and user-shared files remain external runtime data; they are not embedded into the executable.

---

## HTTPS and Browser Security Warnings

Enable HTTPS with:

```bash
shdir --https
```

shdir uses a temporary self-signed TLS certificate. A browser may show a certificate warning because the certificate is not issued by a publicly trusted Certificate Authority (CA).

**A certificate warning does not, by itself, mean that TLS encryption is disabled.** HTTPS can encrypt the connection while the browser still cannot verify the server's identity through a trusted certificate chain.

A self-signed certificate does not provide the same authenticated server identity as a certificate issued by a CA trusted by the device. Do not ignore certificate warnings on networks or devices you do not trust.

For regular use without browser warnings, use a certificate trusted by the devices that connect to shdir. HTTPS does not replace authentication: use `--auth` or `--code` when access should be restricted.

---

## Security and Privacy

shdir is designed for convenient file sharing within a trusted local network. It is not intended to be an exposed public file-hosting service.

### Network access

The server is intended to be reachable by other devices on the local network. Without authentication, anyone who can reach the server may be able to browse and download files from the shared directory.

### Authentication

Enable authentication with:

```bash
shdir --auth
```

Or provide a custom access code:

```bash
shdir --code YOUR_ACCESS_CODE
```

Keep the code private. Anyone who knows it may be able to access the server while it is running. Authentication is shared by all clients; there are no individual accounts.

> **Implementation note:** the current authentication flow uses the access code as the value of the HTTP-only authorization cookie. It is not a separate, independently generated server-side session token. Avoid treating this mechanism as equivalent to per-device sessions or a full account system.

### HTTPS

Without HTTPS, the connection is not protected by TLS. On an untrusted network, other parties may be able to observe traffic, including authentication data. HTTPS with a self-signed certificate encrypts traffic, but does not automatically establish a trusted server identity.

### Shared directory

Everything inside the configured shared directory may be accessible through the web interface. Do not share directories containing passwords, private keys, confidential documents, or other sensitive data unless you intend to make them accessible to connected clients.

### Uploads

Uploads are enabled by default. Use `--no-upload` when clients should only browse and download files.

### Recommended usage

- Use shdir on a trusted private network.
- Enable authentication when other people can access the network.
- Enable HTTPS when traffic should be encrypted.
- Share only the directory that contains the files you intend to expose.
- Stop the server when file sharing is no longer needed.
- Keep the application and its dependencies up to date.

---

## Limitations

- The default server port is `8000`.
- Authentication uses one shared access code, not individual accounts or per-user permissions.
- HTTPS uses a temporary self-signed certificate, so browsers may display a trust warning.
- Messaging is text-based; chat file attachments are not supported.
- The messaging interface does not provide read receipts or online presence indicators.
- The file manager does not provide a general-purpose file rename or delete interface.
- Access from another device depends on the local network configuration and host firewall.

---

## Technology Stack

| Technology | Purpose |
| --- | --- |
| Rust | Application implementation |
| Axum | HTTP routing and request handling |
| Tokio | Asynchronous runtime and I/O |
| SQLx | SQLite database access and migrations |
| SQLite | Persistent chat and message storage |
| MiniJinja | HTML template rendering |
| rust-embed | Embedding templates and static assets into the executable |
| axum-server / rustls | HTTPS server support |
| rcgen | Temporary TLS certificate generation |
| Clap | Command-line argument parsing |
| qrcode | Terminal QR code generation |
| Serde | Data serialization and form/model support |

---

## Project Structure

The exact set of files may evolve, but the project is organized around these components:

```text
shdir/
├── migrations/             # SQLite schema migrations
├── templates/              # MiniJinja HTML templates and SVG icons
├── static/                 # CSS, JavaScript, and other browser assets
├── src/
│   ├── main.rs             # Application entry point and router setup
│   ├── cli.rs              # Command-line arguments and QR code output
│   ├── embedded.rs         # Embedded templates and static assets
│   ├── state.rs            # Shared application state
│   ├── colors.rs           # Terminal colors
│   ├── database/
│   │   ├── mod.rs          # Database operations
│   │   └── models.rs       # Chat and message models
│   ├── security/
│   │   ├── auth.rs         # Authentication configuration
│   │   ├── middleware.rs   # Request authorization middleware
│   │   └── session.rs      # Session-related code
│   └── server/
│       ├── mod.rs
│       ├── files.rs        # File and directory handlers
│       ├── filesystem.rs   # Filesystem operations and path checks
│       └── chats.rs        # Chat and message handlers
├── Cargo.toml
├── Cargo.lock
├── README.md
└── LICENSE
```

---

## Development

Contributions are welcome!

### Set up the project

```bash
git clone https://github.com/akldrix/shdir.git
cd shdir
```

Build and run the application in development mode:

```bash
cargo run
```

Run it with application arguments:

```bash
cargo run -- --auth
```

Build the optimized executable:

```bash
cargo build --release
```

### Useful checks

```bash
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --all-features -- -D warnings
```

### Contributing guidelines

When contributing, please:

1. Check existing issues before opening a new one.
2. Describe the problem or proposed improvement clearly.
3. Keep changes focused and consistent with the existing codebase.
4. Run formatting, tests, and lint checks before submitting a pull request.
5. Include relevant screenshots for user-interface changes.

For larger changes, consider opening an issue first to discuss the proposed change.

### Reporting bugs

When reporting a bug, please include:

- Your operating system and architecture.
- Rust version (`rustc --version`).
- shdir version or Git commit.
- The command used to start the server.
- Relevant terminal output (remove access codes and other secrets).
- Steps required to reproduce the issue.

Never include access codes, passwords, private keys, or sensitive file contents in bug reports.

---

## License

shdir is licensed under the **GNU General Public License v3.0 (GPL-3.0)**.

See the `LICENSE` file for the full license text.

---

<p align="center">
  Made for simple and private file sharing.
</p>
