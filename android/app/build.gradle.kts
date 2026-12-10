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
        versionCode = 16
        versionName = "0.16"
    }

    // Assinatura fixa: o GitHub Actions grava a chave em app/release.jks a partir
    // dos segredos ANDROID_KEYSTORE_B64 / ANDROID_KEYSTORE_PASSWORD.
    val ksFile = file("release.jks")
    val ksPass = System.getenv("ANDROID_KEYSTORE_PASSWORD")
    if (ksFile.exists() && ksPass != null) {
        signingConfigs {
            create("fixed") {
                storeFile = ksFile
                storePassword = ksPass
                keyAlias = "airswitch"
                keyPassword = ksPass
            }
        }
        buildTypes {
            getByName("debug") { signingConfig = signingConfigs.getByName("fixed") }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}
