#!/usr/bin/env bash
# Membuat app.apk (Termux, Linux, atau GitHub Actions)
set -euo pipefail
cd "$(dirname "$0")"
jar="${ANDROID_JAR:-}"
for c in "${PREFIX:-}/share/aapt/android.jar" "${ANDROID_HOME:-/usr/lib/android-sdk}"/platforms/*/android.jar; do
    [[ -z "$jar" && -f "$c" ]] && jar="$c"
done
[[ -n "$jar" ]] || { echo "android.jar tidak ditemukan"; exit 1; }
# alat di Android SDK
for d in "${ANDROID_HOME:-/usr/lib/android-sdk}"/build-tools/*; do [[ -d "$d" ]] && PATH="$PATH:$d"; done
for a in aapt apksigner javac keytool; do command -v "$a" >/dev/null || { echo "$a belum terpasang"; exit 1; }; done

rm -rf obj dex app.apk belum.apk; mkdir -p obj dex
echo "[1/4] sumber daya"
aapt package -f -M AndroidManifest.xml -S res -A assets -I "$jar" -F belum.apk
echo "[2/4] java"
# nyala ulang otomatis butuh android.jar API 26+
if [[ "$(unzip -l "$jar" | grep -c android/webkit/RenderProcessGoneDetail)" == 0 ]]; then
    sed -i '/\/\/@R$/d' src/MainActivity.java
    echo "catatan: android.jar lama, APK tanpa nyala ulang otomatis"
fi
javac -nowarn -Xlint:-options -source 8 -target 8 -bootclasspath "$jar" -d obj src/MainActivity.java 2>/dev/null \
    || javac -Xlint:-options -source 8 -target 8 -classpath "$jar" -d obj src/MainActivity.java
echo "[3/4] dex"
kelas=$(cd obj && find . -name '*.class')
if command -v d8 >/dev/null; then
    (cd obj && d8 --min-api 21 --output ../dex $kelas)
else
    dx="$(command -v dx || command -v dalvik-exchange)"
    "$dx" --dex --min-sdk-version=21 --output=dex/classes.dex obj
fi
(cd dex && aapt add ../belum.apk classes.dex >/dev/null)
if command -v zipalign >/dev/null; then zipalign -f 4 belum.apk rata.apk && mv rata.apk belum.apk; fi
echo "[4/4] tanda tangan"
kunci="${CLASE_KUNCI:-$HOME/.clase/kunci.keystore}"
if [[ ! -f "$kunci" ]]; then
    mkdir -p "$(dirname "$kunci")"
    keytool -genkeypair -keystore "$kunci" -storepass clase123 -keypass clase123 -alias clase \
        -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Clase" >/dev/null 2>&1
fi
apksigner sign --ks "$kunci" --ks-pass pass:clase123 --ks-key-alias clase --out app.apk belum.apk
rm -rf obj dex belum.apk app.apk.idsig
