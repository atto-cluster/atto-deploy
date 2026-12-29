FROM ubuntu:24.04
COPY --chmod=0555 atto-node /usr/local/bin/atto-node
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/atto-node"]

