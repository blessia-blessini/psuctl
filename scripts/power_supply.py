from ka3005p import PowerSupply  # from psuctl in future versions, old name kept for drop-in replacement in versions before 0.8.0

def main():
    power_supply = PowerSupply()
    print(f"Current Voltage: {power_supply.voltage}")


if __name__ == '__main__':
    main()

