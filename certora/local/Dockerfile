# Local Certora Soroban Prover, with no Certora cloud key and no host installs.
# Build and run it with certora/local/prove.sh.

ARG DEBIAN_RELEASE=trixie

FROM debian:${DEBIAN_RELEASE}-slim AS base
ARG TARGETARCH
ARG JDK_VERSION=19.0.2+7
ARG RUST_TOOLCHAIN=1.95.0
ARG Z3_VERSION=5.5.0
ARG CVC5_VERSION=1.4.2
ARG BITWUZLA_VERSION=0.11.1
ARG RUSTFILT_VERSION=0.2.2

ENV DEBIAN_FRONTEND=noninteractive \
    JAVA_HOME=/opt/jdk \
    RUSTUP_HOME=/opt/rustup \
    CARGO_HOME=/opt/cargo \
    CERTORA=/opt/certora \
    VIRTUAL_ENV=/opt/venv
ENV PATH=/opt/venv/bin:/opt/certora:/opt/jdk/bin:/opt/cargo/bin:/opt/solvers:${PATH}

# build-essential: cargo links the build scripts and proc-macros of the contract.
# llvm: llvm-symbolizer and llvm-dwarfdump, which the prover reads the wasm debug info with.
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      ca-certificates curl unzip git build-essential llvm python3 python3-venv \
 && rm -rf /var/lib/apt/lists/*

RUN set -eux; \
    case "$TARGETARCH" in \
      arm64) jdk_arch=aarch64; solver_arch=arm64 ;; \
      amd64) jdk_arch=x64; solver_arch=x86_64 ;; \
      *) echo "unsupported architecture: $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    mkdir -p "$JAVA_HOME" /opt/solvers; \
    curl -fsSL "https://api.adoptium.net/v3/binary/version/jdk-$(echo "$JDK_VERSION" | sed 's/+/%2B/')/linux/${jdk_arch}/jdk/hotspot/normal/eclipse" \
      | tar -xz -C "$JAVA_HOME" --strip-components=1; \
    curl -fsSL -o /tmp/cvc5.zip \
      "https://github.com/cvc5/cvc5/releases/download/cvc5-${CVC5_VERSION}/cvc5-Linux-${solver_arch}-static.zip"; \
    unzip -j /tmp/cvc5.zip '*/bin/cvc5' -d /opt/solvers; \
    rm /tmp/cvc5.zip; \
    curl -fsSL -o /tmp/bitwuzla.zip \
      "https://github.com/bitwuzla/bitwuzla/releases/download/${BITWUZLA_VERSION}/Bitwuzla-Linux-${solver_arch}-static.zip"; \
    unzip -j /tmp/bitwuzla.zip '*/bin/bitwuzla' -d /opt/solvers; \
    rm /tmp/bitwuzla.zip; \
    java -version; cvc5 --version | head -1; bitwuzla --version

# z3 comes from its PyPI wheel: the release zip for x86_64 needs a newer glibc than Debian has.
RUN python3 -m venv "$VIRTUAL_ENV" \
 && pip install --no-cache-dir "z3-solver==${Z3_VERSION}.0" \
 && ln -s "$(python -c 'import z3, os; print(os.path.join(os.path.dirname(z3.__file__), "bin", "z3"))')" /opt/solvers/z3 \
 && z3 --version

RUN curl -fsSL https://sh.rustup.rs \
      | sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$RUST_TOOLCHAIN" \
 && rustup target add --toolchain "$RUST_TOOLCHAIN" wasm32v1-none \
 && cargo install --locked --root /opt/cargo "rustfilt@${RUSTFILT_VERSION}" \
 && rm -rf /opt/cargo/registry /opt/cargo/git


FROM base AS prover
ARG PROVER_REPO=https://github.com/Certora/CertoraProver.git
ARG PROVER_COMMIT=b65ac9c28aa22f5016bab6a586ae6625efa588ec
WORKDIR /src
RUN git clone --filter=blob:none "$PROVER_REPO" . && git checkout "$PROVER_COMMIT"
RUN pip install --no-cache-dir -r scripts/certora_cli_requirements.txt
RUN ./gradlew --no-daemon copy-assets && test -f "$CERTORA/emv.jar" && test -x "$CERTORA/tac_optimizer"


FROM base
COPY --from=prover /opt/certora /opt/certora
COPY --from=prover /opt/venv /opt/venv
WORKDIR /work
