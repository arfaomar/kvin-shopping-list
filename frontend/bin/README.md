# Instructions

Shopping List frontend requires a tailwindcss binary to be present in the `frontend/bin` directory.
You may download the appropriate binary for your operating system from the [Tailwind CSS GitHub releases page](https://github.com/tailwindlabs/tailwindcss/releases).

After downloading and placing the binary in the `frontend/bin` directory, adjust its path based on the binary name for your operating system in `frontend/Trunk.toml`.

```toml
[build]
dist = "../public"

[[hooks]]
stage = "pre_build"
command = "frontend/bin/your-filename-here"  # Replace with the actual binary name
command_arguments = [
    "-i", "styles/tailwind.css",
    "-o", "../public/tailwind.css",
    "--content", "index.html,src/**/*.rs",
    "-m"
]

[env]
API_BASE_URL = { value = "${API_BASE_URL}" }
```