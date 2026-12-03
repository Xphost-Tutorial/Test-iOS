package com.xphost.renrs

import android.os.Bundle
import androidx.activity.enableEdgeToEdge

class MainActivity : WryActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
    }
}