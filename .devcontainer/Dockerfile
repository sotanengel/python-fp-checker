FROM mcr.microsoft.com/devcontainers/rust:1-1-bookworm

COPY requirements-dev.txt /tmp/requirements-dev.txt

RUN apt-get update \
    && apt-get install -y --no-install-recommends python3 python3-pip python3-venv pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

RUN cargo install cargo-edit --version 0.13.7 \
    && cargo install cargo-audit --version 0.21.2

RUN python3 -m pip install --no-cache-dir -r /tmp/requirements-dev.txt
