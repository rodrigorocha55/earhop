plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "dev.rodrigo.airswitch"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.rodrigo.airswitch"
        minSdk = 31
        targetSdk = 35
        versionCode = 1
        versionName = "0.1"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}

dependencies {
    // Libera o acesso às APIs ocultas do Android (BluetoothA2dp.connect etc.)
    implementation("org.lsposed.hiddenapibypass:hiddenapibypass:4.3")
}
