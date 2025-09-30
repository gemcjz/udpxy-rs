FROM rust:1.89.0   as   build

WORKDIR /tmp

COPY ./ /tmp/udpxy-rs

RUN cd udpxy-rs && \
    cargo build --release

FROM debian:stable

EXPOSE 4022/tcp

RUN export DEBIAN_FRONTEND=noninteractive &&\
        apt-get update && \
        apt-get autoremove -y && \
        apt-get clean -y && \
        rm -rf /var/lib/apt/lists/*dic

COPY --from=build /tmp/udpxy-rs/target/release/app /usr/bin/udpxy-rs

WORKDIR /tmp

CMD ["/usr/bin/udpxy-rs", "--listen", "0.0.0.0", "--port", "4022"]