# 多阶段构建：编译期用完整 rust 镜像，运行期用 distroless 最小镜像（体积 ~30MB）
FROM rust:slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM gcr.io/distroless/cc-debian12
COPY --from=builder /app/target/release/github-contrib-backend /usr/local/bin/app
# Koyeb 默认 http 端口 8000
ENV PORT=8000
EXPOSE 8000
USER nonroot
ENTRYPOINT ["app"]
