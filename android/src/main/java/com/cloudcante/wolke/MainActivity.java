package com.cloudcante.wolke;

import android.app.Activity;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.TextView;

public final class MainActivity extends Activity {
    static {
        System.loadLibrary("wolke");
    }

    private static native int nativeProbe();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        int result = nativeProbe();
        TextView message = new TextView(this);
        message.setGravity(Gravity.CENTER);
        message.setTextSize(24);
        message.setText("Wolke\n\nRust is running\nNative result: " + result);
        setContentView(message);
    }
}
