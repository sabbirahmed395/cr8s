FROM rust:latest

WORKDIR /app

# Required by Diesel's PostgresSQL backend
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        libpq-dev \
        pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY . .

RUN cargo install diesel_cli --no-default-features --features postgres --locked
RUN cargo install cargo-watch --locked

CMD [ "cargo", "watch", "--why", "-x", "build" ]