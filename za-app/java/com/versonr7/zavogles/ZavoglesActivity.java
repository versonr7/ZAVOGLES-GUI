package com.versonr7.zavogles;

import android.app.Activity;
import android.content.Context;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;
import android.os.BatteryManager;
import android.os.Build;
import android.os.Bundle;
import java.util.Calendar;
import android.view.Choreographer;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import android.util.Log;

public class ZavoglesActivity extends Activity
        implements SurfaceHolder.Callback, SensorEventListener, Choreographer.FrameCallback {
    private static final String TAG = "ZAVOGLES";
    private static final long MIN_FRAME_INTERVAL_NS = 14_000_000L; // keeps ~60 FPS even on 120/144Hz

    static {
        System.loadLibrary("za_app");
    }

    public static native void nativeOnCreate();
    public static native void nativeOnSurfaceCreated(Surface surface);
    public static native void nativeOnSurfaceChanged(int width, int height);
    public static native void nativeOnSurfaceDestroyed();
    public static native void nativeOnPause();
    public static native void nativeOnResume();
    public static native void nativeOnDestroy();
    public static native void nativeOnTouch(float x, float y, int action);
    public static native void nativeOnShake(float intensity);
    public static native void nativeOnSystemInfo(int hour, int minute, int batteryPct);
    public static native void nativeOnFrame();
    public static native void nativeOnRenderThreadExit();

    private SurfaceView surfaceView;
    private volatile boolean running = false;
    private volatile boolean surfaceValid = false;
    private Thread renderThread;
    private final Object threadLock = new Object();

    // Hardware VSync signaling (UI Choreographer -> ZA-Render thread)
    private final Object frameLock = new Object();
    private boolean vsyncPending = false;
    private long lastFrameTimeNs = 0L;

    // Real device accelerometer shake detection
    private SensorManager sensorManager;
    private Sensor accelerometer;
    private float lastAccel = SensorManager.GRAVITY_EARTH;

    // Periodic clock & battery update (every 5 seconds)
    private long lastSysInfoNs = 0L;

    private void pushSystemInfo() {
        Calendar cal = Calendar.getInstance();
        int hour = cal.get(Calendar.HOUR_OF_DAY);
        int minute = cal.get(Calendar.MINUTE);
        int battery = -1;
        try {
            BatteryManager bm = (BatteryManager) getSystemService(Context.BATTERY_SERVICE);
            if (bm != null) {
                battery = bm.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY);
            }
        } catch (Exception ignored) {
        }
        nativeOnSystemInfo(hour, minute, battery);
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Log.i(TAG, "Activity onCreate");

        requestWindowFeature(Window.FEATURE_NO_TITLE);
        getWindow().setFlags(
            WindowManager.LayoutParams.FLAG_FULLSCREEN,
            WindowManager.LayoutParams.FLAG_FULLSCREEN
        );
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);

        surfaceView = new SurfaceView(this);
        surfaceView.getHolder().addCallback(this);
        setContentView(surfaceView);
        hideSystemUI();

        sensorManager = (SensorManager) getSystemService(Context.SENSOR_SERVICE);
        if (sensorManager != null) {
            accelerometer = sensorManager.getDefaultSensor(Sensor.TYPE_ACCELEROMETER);
        }

        nativeOnCreate();
    }

    private void hideSystemUI() {
        View decorView = getWindow().getDecorView();
        decorView.setSystemUiVisibility(
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
            | View.SYSTEM_UI_FLAG_FULLSCREEN
            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        );
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemUI();
        }
    }

    private void applySurfaceFrameRate(Surface surface) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R && surface != null && surface.isValid()) {
            try {
                surface.setFrameRate(60.0f, Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE);
            } catch (Exception e) {
                Log.w(TAG, "setFrameRate not supported: " + e.getMessage());
            }
        }
    }

    private void startRenderThread() {
        synchronized (threadLock) {
            if (renderThread != null && renderThread.isAlive()) return;
            running = true;
            lastFrameTimeNs = 0L;
            synchronized (frameLock) {
                vsyncPending = false;
            }
            renderThread = new Thread(this::renderLoop, "ZA-Render");
            renderThread.start();
            Choreographer.getInstance().postFrameCallback(this);
        }
    }

    private void stopRenderThread() {
        Choreographer.getInstance().removeFrameCallback(this);
        Thread t;
        synchronized (threadLock) {
            running = false;
            t = renderThread;
            renderThread = null;
        }
        synchronized (frameLock) {
            frameLock.notifyAll();
        }
        if (t != null) {
            try {
                t.join(2000);
            } catch (InterruptedException e) {
                Log.e(TAG, "join interrupted", e);
            }
        }
    }

    @Override
    public void doFrame(long frameTimeNanos) {
        if (!running) return;

        if (lastSysInfoNs == 0L || (frameTimeNanos - lastSysInfoNs) >= 5_000_000_000L) {
            lastSysInfoNs = frameTimeNanos;
            pushSystemInfo();
        }

        if (lastFrameTimeNs == 0L || (frameTimeNanos - lastFrameTimeNs) >= MIN_FRAME_INTERVAL_NS) {
            lastFrameTimeNs = frameTimeNanos;
            synchronized (frameLock) {
                vsyncPending = true;
                frameLock.notifyAll();
            }
        }

        Choreographer.getInstance().postFrameCallback(this);
    }

    @Override
    protected void onPause() {
        super.onPause();
        Log.i(TAG, "Activity onPause");
        if (sensorManager != null) {
            sensorManager.unregisterListener(this);
        }
        nativeOnPause();
        stopRenderThread();
    }

    @Override
    protected void onResume() {
        super.onResume();
        hideSystemUI();
        if (sensorManager != null && accelerometer != null) {
            sensorManager.registerListener(this, accelerometer, SensorManager.SENSOR_DELAY_UI);
        }
        nativeOnResume();
        if (surfaceValid) {
            Surface s = surfaceView.getHolder().getSurface();
            applySurfaceFrameRate(s);
            nativeOnSurfaceCreated(s);
            startRenderThread();
        }
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        Log.i(TAG, "Activity onDestroy");
        stopRenderThread();
        nativeOnDestroy();
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        nativeOnTouch(event.getX(), event.getY(), event.getActionMasked());
        return true;
    }

    @Override
    public void onSensorChanged(SensorEvent event) {
        if (event.sensor.getType() != Sensor.TYPE_ACCELEROMETER) return;
        float x = event.values[0];
        float y = event.values[1];
        float z = event.values[2];
        float mag = (float) Math.sqrt(x * x + y * y + z * z);
        float delta = Math.abs(mag - lastAccel);
        lastAccel = mag;

        if (delta > 4.5f) {
            float intensity = Math.min((delta - 3.5f) * 0.45f, 3.0f);
            nativeOnShake(intensity);
        }
    }

    @Override
    public void onAccuracyChanged(Sensor sensor, int accuracy) {
        // Not needed
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        Log.i(TAG, "Surface created");
        stopRenderThread();
        surfaceValid = true;
        Surface s = holder.getSurface();
        applySurfaceFrameRate(s);
        nativeOnSurfaceCreated(s);
        startRenderThread();
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        Log.i(TAG, "Surface changed: " + width + "x" + height);
        nativeOnSurfaceChanged(width, height);
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        Log.i(TAG, "Surface destroyed");
        surfaceValid = false;
        stopRenderThread();
        nativeOnSurfaceDestroyed();
    }

    private void renderLoop() {
        while (running) {
            synchronized (frameLock) {
                while (running && !vsyncPending) {
                    try {
                        frameLock.wait();
                    } catch (InterruptedException e) {
                        break;
                    }
                }
                if (!running) break;
                vsyncPending = false;
            }
            nativeOnFrame();
        }
        nativeOnRenderThreadExit();
    }
}
