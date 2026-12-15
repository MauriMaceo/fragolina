#!/usr/bin/env bash
# Compila y firma el APK de release.
#
# Las credenciales del keystore NO viven en el repositorio. cargo-apk2 las lee
# de CARGO_APK_RELEASE_KEYSTORE y CARGO_APK_RELEASE_KEYSTORE_PASSWORD, y este
# script las carga desde $FRAGOLINA_SIGNING_ENV (por defecto
# ~/.config/fragolina/signing.env).
#
# Uso: ./scripts/build-release.sh [argumentos extra para cargo apk2 build]

set -euo pipefail

SIGNING_ENV="${FRAGOLINA_SIGNING_ENV:-$HOME/.config/fragolina/signing.env}"

if [[ -f "$SIGNING_ENV" ]]; then
    set -a
    # shellcheck disable=SC1090
    source "$SIGNING_ENV"
    set +a
else
    echo "aviso: no existe $SIGNING_ENV; se usan las variables del entorno" >&2
fi

: "${CARGO_APK_RELEASE_KEYSTORE:?define CARGO_APK_RELEASE_KEYSTORE (ver README, seccion Firma)}"
: "${CARGO_APK_RELEASE_KEYSTORE_PASSWORD:?define CARGO_APK_RELEASE_KEYSTORE_PASSWORD (ver README, seccion Firma)}"

cd "$(dirname "${BASH_SOURCE[0]}")/.."

# FUERZA EL TARGET LIBRERÍA: SIN --LIB, CARGO-APK2 PUEDE ELEGIR UN EXAMPLE //
exec cargo apk2 build --lib --target aarch64-linux-android --release "$@"
