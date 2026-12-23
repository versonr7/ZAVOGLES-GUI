package com.versonr7.zavogles;

import android.app.Activity;
import android.os.Bundle;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import android.util.Log;

public class ZavoglesActivity extends Activity implements SurfaceHolder.Callback {
    private static final String TAG = "ZAVOGLES";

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
    public static native void nativeOnFrame();
    public static native void nativeOnRenderThreadExit();

    private SurfaceView surfaceView;
    private volatile boolean running = false;
    private volatile boolean surfaceValid = false;
    private Thread renderThread;
    private final Object threadLock = new Object();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Log.i(TAG, "Activity onCreate");

        // Remove title bar & go fullscreen before setContentView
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

    private void startRenderThread() {
        synchronized (threadLock) {
            if (renderThread != null && renderThread.isAlive()) return;
            running = true;
            renderThread = new Thread(this::renderLoop, "ZA-Render");
            renderThread.start();
        }
    }

    private void stopRenderThread() {
        Thread t;
        synchronized (threadLock) {
            running = false;
            t = renderThread;
            renderThread = null;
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
    protected void onPause() {
        super.onPause();
        Log.i(TAG, "Activity onPause");
        nativeOnPause();
        stopRenderThread();
    }

    @Override
    protected void onResume() {
        super.onResume();
        hideSystemUI();
        nativeOnResume();
        if (surfaceValid) {
            nativeOnSurfaceCreated(surfaceView.getHolder().getSurface());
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
    public void surfaceCreated(SurfaceHolder holder) {
        Log.i(TAG, "Surface created");
        stopRenderThread();
        surfaceValid = true;
        nativeOnSurfaceCreated(holder.getSurface());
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
            nativeOnFrame();
            try {
                Thread.sleep(16);
            } catch (InterruptedException e) {
                break;
            }
        }
        nativeOnRenderThreadExit();
    }
}
