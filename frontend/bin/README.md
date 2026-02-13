# Tailwind CSS Binary

This directory contains the Tailwind CSS binary, which is **essential** for the frontend to build correctly. Trunk, the build tool for this project, uses this binary to compile the Tailwind CSS styles into a single CSS file that is included in the final application.

## Why is this important?

Without the Tailwind CSS binary, the application's styles will not be generated, resulting in a completely unstyled user interface.

## Instructions

The correct Tailwind CSS binary for Windows (`tailwindcss.exe`) is already included in this directory. If you are using a different operating system, you will need to download the appropriate binary from the [Tailwind CSS GitHub releases page](https://github.com/tailwindlabs/tailwindcss/releases) and replace the existing `tailwindcss.exe` file.

The `frontend/Trunk.toml` file is already configured to use this binary. You should not need to make any changes to it.

```toml
[build]
dist = "../public"

[[hooks]]
stage = "pre_build"
command = "bin/tailwindcss.exe"
command_arguments = [
    "-i", "styles/tailwind.css",
    "-o", "../public/tailwind.css",
    "--content", "index.html,src/**/*.rs",
    "-m"
]

[env]
API_BASE_URL = { value = "${API_BASE_URL}" }
```