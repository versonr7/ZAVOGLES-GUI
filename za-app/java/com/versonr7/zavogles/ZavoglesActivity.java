package com.versonr7.zavogles;

import android.app.Activity;
import android.os.Bundle;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.util.Log;

public class ZavoglesActivity extends Activity implements SurfaceHolder.Callback {
    private static final String TAG = "ZAVOGLES";

    static { System.loadLibrary("za_app"); }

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
    private volatile boolean running = false;      // ✅ volatile: رؤية صحيحة بين الخيوط
    private volatile boolean surfaceValid = false; // ✅ هل السطح موجود حالياً؟
    private Thread renderThread;
    private final Object threadLock = new Object();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Log.i(TAG, "Activity onCreate");
        surfaceView = new SurfaceView(this);
        surfaceView.getHolder().addCallback(this);
        setContentView(surfaceView);
        nativeOnCreate();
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
            try { t.join(2000); } // الخيط ينظف GL بنفسه قبل ما نكمل
            catch (InterruptedException e) { Log.e(TAG, "join interrupted", e); }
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
        nativeOnResume();
        // ✅ إذا السطح بعده موجود (pause بدون هدم السطح): أعد بناء السياق والخيط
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
        stopRenderThread(); // ✅ لا تتجاهل السطح الجديد: وكّف القديم ونظّف أولاً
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
        stopRenderThread(); // join قبل ما ينهدم السطح فعلياً
        nativeOnSurfaceDestroyed();
    }

    private void renderLoop() {
        while (running) {
            nativeOnFrame();
            try { Thread.sleep(16); }
            catch (InterruptedException e) { break; }
        }
        nativeOnRenderThreadExit(); // تنظيف GL على نفس خيط الرسم ✅
    }
}