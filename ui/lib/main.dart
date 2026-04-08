import 'package:flutter/material.dart';
import 'package:tray_manager/tray_manager.dart';
import 'package:void_ui/src/rust/api/simple.dart';
import 'dart:io';
import 'package:void_ui/src/rust/frb_generated.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  // Initialize Rust library
  await RustLib.init();
  
  // Initialize tray icon
  await trayManager.setIcon(
    Platform.isWindows ? 'assets/app_icon.ico' : 'assets/app_icon.png',
  );
  
  Menu menu = Menu(
    items: [
      MenuItem(
        key: 'show_window',
        label: 'VOID Settings',
      ),
      MenuItem.separator(),
      MenuItem(
        key: 'exit_app',
        label: 'Quit',
      ),
    ],
  );
  
  await trayManager.setContextMenu(menu);

  // Start the VOID daemon in background
  try {
    startDaemon();
    print("VOID Daemon started successfully.");
  } catch (e) {
    print("Failed to start VOID daemon: $e");
  }

  runApp(const MyApp());
}

class MyApp extends StatefulWidget {
  const MyApp({super.key});

  @override
  State<MyApp> createState() => _MyAppState();
}

class _MyAppState extends State<MyApp> with TrayListener {
  @override
  void initState() {
    super.initState();
    trayManager.addListener(this);
  }

  @override
  void dispose() {
    trayManager.removeListener(this);
    super.dispose();
  }

  // @override
  // void onTrayIconRightMouseDown(TrayIconRightMouseDownEvent event) {
  //   trayManager.popUpContextMenu();
  // }

  @override
  void onTrayMenuItemClick(MenuItem menuItem) {
    if (menuItem.key == 'show_window') {
      print("Show Settings clicked");
    } else if (menuItem.key == 'exit_app') {
      exit(0);
    }
  }

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      debugShowCheckedModeBanner: false,
      home: Scaffold(
        appBar: AppBar(title: const Text('VOID Daemon')),
        body: const Center(
          child: Text('VOID is running in the background.\nCheck the system tray (menu bar).', textAlign: TextAlign.center),
        ),
      ),
    );
  }
}
