package com.nodescaleai.neoos;

import android.app.Activity;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.LinearLayout;
import android.widget.TextView;

/** Minimal Android host screen for the NeoOS native foundation. */
public final class MainActivity extends Activity {
    private TextView status;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setGravity(Gravity.CENTER_VERTICAL);
        root.setPadding(32, 32, 32, 32);

        TextView title = new TextView(this);
        title.setText("NeoOS");
        title.setTextSize(32);
        title.setGravity(Gravity.CENTER_HORIZONTAL);
        root.addView(title);

        TextView subtitle = new TextView(this);
        subtitle.setText("Android-hosted compatibility platform");
        subtitle.setTextSize(14);
        subtitle.setGravity(Gravity.CENTER_HORIZONTAL);
        root.addView(subtitle);

        status = new TextView(this);
        status.setTextSize(16);
        status.setPadding(0, 32, 0, 0);
        root.addView(status);

        setContentView(root);
        renderStatus();
    }

    private void renderStatus() {
        DeviceProfile profile = DeviceProfile.detect(this);
        StringBuilder info = new StringBuilder(profile.summary()).append("\n\n");

        if (NativeBridge.isProtocolCompatible()) {
            info.append("Native bridge: connected (protocol ")
                    .append(NativeBridge.bridgeProtocolVersion()).append(")\n");
            info.append("Runtime capabilities: 0x")
                    .append(Long.toHexString(NativeBridge.runtimeCapabilities())).append('\n');
            info.append("Platform: ").append(NativeBridge.platformName()).append('\n');
            info.append("Engine: ").append(NativeBridge.engineName()).append('\n');
            info.append("Native API: ").append(NativeBridge.apiVersion());
        } else if (NativeBridge.isAvailable()) {
            info.append("Native bridge: incompatible protocol\n");
            info.append("Expected protocol: ").append(NativeBridge.PROTOCOL_VERSION);
        } else {
            info.append("Native bridge: unavailable\n");
            info.append("Check the native build and device ABI.");
        }
        status.setText(info.toString());
    }
}
