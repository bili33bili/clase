package @PAKET@;

import android.app.Activity;
import android.os.Bundle;
import android.webkit.JavascriptInterface;
import android.webkit.RenderProcessGoneDetail; //@R
import android.webkit.WebView;
import android.webkit.WebViewClient;

public class MainActivity extends Activity {
    @Override
    protected void onCreate(Bundle b) {
        super.onCreate(b);
        WebView w = new WebView(this);
        w.getSettings().setJavaScriptEnabled(true);
        w.getSettings().setDomStorageEnabled(true);
        w.setWebViewClient(new WebViewClient() {
            // hanya halaman bawaan APK yang boleh dibuka
            @Override
            public boolean shouldOverrideUrlLoading(WebView v, String url) {
                return !url.startsWith("file:///android_asset/");
            }
            // proses halaman dimatikan (mis. RAM habis): nyalakan lagi
            @Override public boolean onRenderProcessGone(WebView v, RenderProcessGoneDetail d) { v.destroy(); recreate(); return true; } //@R
        });
//@JEMBATAN
        setContentView(w);
        w.loadUrl("file:///android_asset/index.html");
    }

    public static class Jembatan {
        private static Process jalankan(String c) throws Exception {
            return new ProcessBuilder("/system/bin/sh", "-c", c).redirectErrorStream(true).start();
        }

        private static String baca(Process p) throws Exception {
            java.io.ByteArrayOutputStream o = new java.io.ByteArrayOutputStream();
            byte[] b = new byte[4096];
            int n;
            while ((n = p.getInputStream().read(b)) > 0) o.write(b, 0, n);
            return o.toString("UTF-8");
        }

        @JavascriptInterface
        public String keluaran(String c) {
            try { return baca(jalankan(c)); } catch (Exception e) { return ""; }
        }

        @JavascriptInterface
        public int sistem(String c) {
            try { Process p = jalankan(c); baca(p); return p.waitFor(); } catch (Exception e) { return -1; }
        }
    }
}
