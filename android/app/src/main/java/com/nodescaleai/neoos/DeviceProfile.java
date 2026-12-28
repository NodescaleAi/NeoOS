package com.nodescaleai.neoos;

import android.app.Activity;
import android.app.ActivityManager;
import android.os.Build;

import java.util.Locale;

/** Runtime capability snapshot. Virtual RAM/swap is deliberately not counted as physical RAM. */
public final class DeviceProfile {
    public enum Tier { LITE, STANDARD, PLUS }

    public final Tier tier;
    public final long totalRamBytes;
    public final int memoryClassMb;
    public final boolean lowRamDevice;
    public final int androidApi;
    public final String primaryAbi;

    private DeviceProfile(Tier tier, long totalRamBytes, int memoryClassMb,
                          boolean lowRamDevice, int androidApi, String primaryAbi) {
        this.tier = tier;
        this.totalRamBytes = totalRamBytes;
        this.memoryClassMb = memoryClassMb;
        this.lowRamDevice = lowRamDevice;
        this.androidApi = androidApi;
        this.primaryAbi = primaryAbi;
    }

    public static DeviceProfile detect(Activity activity) {
        ActivityManager manager =
                (ActivityManager) activity.getSystemService(Activity.ACTIVITY_SERVICE);
        ActivityManager.MemoryInfo memoryInfo = new ActivityManager.MemoryInfo();
        manager.getMemoryInfo(memoryInfo);

        long totalRam = memoryInfo.totalMem;
        int memoryClass = manager.getMemoryClass();
        boolean lowRam = Build.VERSION.SDK_INT >= Build.VERSION_CODES.KITKAT
                && manager.isLowRamDevice();
        int api = Build.VERSION.SDK_INT;
        String abi = Build.SUPPORTED_ABIS.length == 0 ? "unknown" : Build.SUPPORTED_ABIS[0];

        double totalGb = totalRam / (1024.0 * 1024.0 * 1024.0);
        Tier tier;
        if (lowRam || totalGb < 3.0 || memoryClass < 192) {
            tier = Tier.LITE;
        } else if (totalGb >= 6.0 && memoryClass >= 256 && api >= 29) {
            tier = Tier.PLUS;
        } else {
            tier = Tier.STANDARD;
        }
        return new DeviceProfile(tier, totalRam, memoryClass, lowRam, api, abi);
    }

    public String physicalRamLabel() {
        return String.format(Locale.US, "%.1f GB (system-reported)",
                totalRamBytes / (1024.0 * 1024.0 * 1024.0));
    }

    public String summary() {
        return "Performance profile: " + tier + "\n"
                + "Physical RAM: " + physicalRamLabel() + "\n"
                + "Android memory class: " + memoryClassMb + " MB\n"
                + "Low-RAM device flag: " + lowRamDevice + "\n"
                + "Android API: " + androidApi + "\n"
                + "Primary ABI: " + primaryAbi + "\n"
                + "Virtual RAM is not counted as physical RAM.";
    }
}
