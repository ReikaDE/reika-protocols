# SPDX-FileCopyrightText: 2026 ReikaDE contributors
# SPDX-License-Identifier: MIT

configuration := "Release"
# Nothing here ships as a program; `just aot` (which CI runs) has nothing to do.
aot_projects := ""
export REIKA_FEED := env("REIKA_FEED", justfile_directory() / "../Avalonia/artifacts/reika-feed")

default:
    @just --list

build:
    cargo build --locked --all-features
    dotnet build -c {{configuration}} -nologo

# The protocol checks, the Rust bindings run end to end, and the C# bindings.
test:
    cargo test --locked --all-features
    dotnet test -c {{configuration}}

lint:
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets --all-features -- -D warnings
    dotnet format --verify-no-changes
    dotnet build -c {{configuration}} -nologo -p:TreatWarningsAsErrors=true

aot:
    #!/bin/sh
    set -eu
    for project in {{aot_projects}}; do
        dotnet publish "$project" -c {{configuration}} -nologo -r linux-x64 -p:PublishAot=true \
            -p:TreatWarningsAsErrors=true -o "artifacts/aot/$(basename "$project")"
    done
