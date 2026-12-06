FROM mcr.microsoft.com/devcontainers/rust:1

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       build-essential tmux python3 python3-venv python3-pip \
    && rm -rf /var/lib/apt/lists/*