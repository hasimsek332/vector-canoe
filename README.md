<h1 align="center">Vector Canoe - CAN LIN FlexRay Network Simulation Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6f42c1?style=flat" alt="Version 2026.1"></p>
​
<p align="center"><i>Vector Canoe - CAN bus simulation, ECU testing, rest-bus analysis, LIN networks</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vector Canoe on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Now</h2>

<p align="center">
  <a href="https://hasimsek332.github.io/vector-canoe/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vector Canoe

Vector CANoe is a development and test environment from Vector Informatik for automotive networks and ECUs. It covers simulation, rest-bus analysis, diagnostics and automated test sequences across CAN, LIN and FlexRay, and runs as a native Windows desktop application.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| Network | Vector VN-series interface or PEAK adapter | Vector VN1640A or VN5610 with current driver |
| Storage | 20 GB free | 50 GB SSD free |
| Product | Licensed CANoe version matching your .cfg | CANoe plus current Vector Driver Library |

## Recipes

### Recipe 1: Create a new CANoe configuration from scratch

Set up a working configuration bound to one CAN channel.

1. Launch CANoe and choose File > New, then pick the CAN template.
2. In the Simulation Setup, right-click the CAN network and select Insert Network Node.
3. Assign a database by clicking Add in the configuration dialog and selecting your .dbc file.
4. Open Hardware > Network Hardware and map the channel to your connected VN interface.
5. Save as a .cfg file, then press F9 to start measurement.

**Gotcha:** A configuration started without a bound database will show raw frames only, so assign the .dbc before writing any CAPL.

### Recipe 2: Send a periodic CAN frame with CAPL

Transmit a repeating message and confirm it on the trace.

1. Double-click your network node to open the CAPL browser.
2. Declare a message variable and set its DLC in the variables block.
3. Add an on start handler that calls setTimer or output the message cyclically.
4. Add an on timer handler that updates signal values and calls output.
5. Compile with F9 and watch the Write window for send confirmations.

**Gotcha:** Cyclic output only runs while measurement is active, so a paused measurement silently stops the timer.

### Recipe 3: Record and replay a bus trace

Capture live traffic and play it back into a simulated node.

1. Open Measurement > Logging and add a new logging block.
2. Choose the .blf output format and set a target folder.
3. Start measurement, exercise the bus, then stop to close the log file.
4. Create a Replay block and point it at the saved .blf file.
5. Start measurement again to feed the recorded frames back onto the channel.

**Gotcha:** Replay timing follows original timestamps, so a log recorded at 500 kbit/s will not match a channel configured for 250 kbit/s.

### Recipe 4: Run a test sequence from the Test Setup

Build and execute an automated test module.

1. Open the Test Setup window and insert a new Test Module.
2. Select the test environment, either CANoe Test Report Viewer format or vTESTstudio export.
3. Add a test case that asserts a signal value after a diagnostic request.
4. Configure the report output path under Test > Test Report.
5. Click Run and inspect pass or fail per case in the report.

**Gotcha:** Test modules need an active measurement context, so launch the sequence from Test Setup rather than from the CAPL browser.

### Recipe 5: Trace diagnostics with a CDD file

Send a diagnostic request and read the ECU response.

1. Open the Diagnostic window and load the .cdd or ODX description file.
2. Add a diagnostic target channel pointing at your VN interface.
3. Pick a service from the request tree and set the parameters.
4. Send the request and read the decoded response in the same panel.
5. Log the exchange to a .blf for later review.

**Gotcha:** An ECU in a different session state rejects most services, so issue the session change request first.

### Recipe 6: Monitor rest-bus behavior on a LIN network
​
Watch LIN scheduling without writing a simulation node.

1. Add a LIN channel under Hardware > Network Hardware and assign the VN interface LIN port.
2. Import the .ldf file to populate the schedule tables.
3. Open the Trace window and filter to the LIN channel.
4. Start measurement and inspect header and response timing per slot.
5. Save the filtered view as a layout for reuse.

**Gotcha:** A LIN channel configured as master will drive headers onto the bus, so switch to slave mode when observing an existing network.

## FAQ

### How do I migrate a CANoe configuration to a newer version?

Open the .cfg in the new version and let the conversion dialog run, then re-check hardware mappings because channel assignments can shift between releases.

### Why does my CAPL node not compile after an update?

The compiler flags calls to functions whose signatures changed, so open the CAPL browser and read the error list before assuming the database is wrong.

### Can CANoe run without a physical VN interface?

Yes, by selecting a simulated channel or a virtual interface in Network Hardware, which is useful for offline configuration work.

### What is the difference between a .blf and an .asc log?

The .blf format is binary and stores more metadata, while .asc is a plain text format that is easier to read but larger and lossier.

## Notes

Vector CANoe is a commercial product of Vector Informatik GmbH. CAN, LIN and FlexRay are specifications maintained by their respective organizations. Windows is a trademark of Microsoft Corporation. All product names are used for identification only.

<!-- m:c7f7370279 -->

