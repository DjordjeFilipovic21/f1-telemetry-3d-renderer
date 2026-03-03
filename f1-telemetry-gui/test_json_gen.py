import sys
import os
import json

# Add src to path
sys.path.append(os.getcwd())

from src.f1_data import load_session, get_race_telemetry, enable_cache

def test_generation():
    print("Testing JSON Telemetry Generation...")
    
    # Try to load a session (using a recent one that might be cached or small)
    # Using 2023 Bahrain as a test case
    try:
        enable_cache()
        print("Loading Session...")
        session = load_session(2023, 1, 'R') # Bahrain 2023 Race
        
        print("Generating Telemetry (this might take a while if not cached)...")
        # this will print to stdout as well
        data = get_race_telemetry(session, 'R')
        
        # Verify Data Structure
        if not isinstance(data, dict):
            print("FAILED: Data is not a dict")
            return
            
        if "frames" not in data:
            print("FAILED: 'frames' key missing")
            return
            
        print(f"SUCCESS: Generated {len(data['frames'])} frames.")
        
        # Check if file exists
        event_name = str(session).replace(" ", "_")
        json_path = f"computed_data/{event_name}_race_telemetry.json"
        
        if os.path.exists(json_path):
            print(f"SUCCESS: JSON file created at {json_path}")
            
            # Verify JSON content
            with open(json_path, 'r') as f:
                loaded = json.load(f)
                print("SUCCESS: JSON file is valid and readable.")
        else:
            print(f"FAILED: JSON file not found at {json_path}")

    except Exception as e:
        print(f"ERROR: {e}")

if __name__ == "__main__":
    test_generation()
