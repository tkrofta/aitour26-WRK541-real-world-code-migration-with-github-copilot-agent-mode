from main import app
from fastapi.testclient import TestClient
import pytest

client = TestClient(app)


def test_root_redirect():
    """Test that root endpoint returns 302 redirect to /docs"""
    response = client.get("/", follow_redirects=False)
    assert response.status_code == 302
    assert response.headers["location"] == "/docs"


def test_root_redirect_followed():
    """Test that following the redirect returns 200"""
    response = client.get("/")  # Follows redirect by default
    assert response.status_code == 200


def test_countries():
    """Test countries endpoint returns correct list"""
    response = client.get("/countries")
    assert response.status_code == 200
    assert sorted(response.json()) == ["England", "France", "Germany", "Italy", "Peru", "Portugal", "Spain"]


def test_countries_response_structure():
    """Test that countries endpoint returns proper structure"""
    response = client.get("/countries")
    countries = response.json()
    assert isinstance(countries, list)
    assert len(countries) == 7
    assert all(isinstance(country, str) for country in countries)


# Monthly Average Endpoint Tests
def test_monthly_average_england_london():
    """Test monthly average for England/London/January"""
    response = client.get("/countries/England/London/January")
    assert response.status_code == 200
    data = response.json()
    assert data == {"high": 45, "low": 36}


def test_monthly_average_different_cities():
    """Test monthly average for different cities"""
    # Test France/Paris
    response = client.get("/countries/France/Paris/June")
    assert response.status_code == 200
    data = response.json()
    assert "high" in data and "low" in data
    
    # Test Spain/Seville
    response = client.get("/countries/Spain/Seville/July")
    assert response.status_code == 200
    data = response.json()
    assert "high" in data and "low" in data
    
    # Test Portugal/Porto
    response = client.get("/countries/Portugal/Porto/December")
    assert response.status_code == 200
    data = response.json()
    assert "high" in data and "low" in data


def test_monthly_average_response_structure():
    """Test that monthly average returns proper structure"""
    response = client.get("/countries/England/London/January")
    data = response.json()
    assert isinstance(data, dict)
    assert "high" in data
    assert "low" in data
    assert isinstance(data["high"], int)
    assert isinstance(data["low"], int)


def test_all_months_available():
    """Test that all 12 months are available for England/London"""
    months = ["January", "February", "March", "April", "May", "June",
              "July", "August", "September", "October", "November", "December"]
    
    for month in months:
        response = client.get(f"/countries/England/London/{month}")
        assert response.status_code == 200, f"Month {month} should be available"
        data = response.json()
        assert "high" in data and "low" in data


def test_all_countries_and_cities():
    """Test that all known country/city combinations work"""
    test_cases = [
        ("England", "London"),
        ("France", "Paris"),
        ("Germany", "Berlin"),
        ("Peru", "Lima"),
        ("Portugal", "Lisbon"),
        ("Portugal", "Porto"),
        ("Italy", "Montepulciano"),
        ("Spain", "Seville")
    ]
    
    for country, city in test_cases:
        response = client.get(f"/countries/{country}/{city}/January")
        assert response.status_code == 200, f"{country}/{city} should be accessible"
        data = response.json()
        assert isinstance(data, dict)
        assert "high" in data and "low" in data


# Error Handling Tests
def test_invalid_country():
    """Test that invalid country raises KeyError (should be handled by API)"""
    with pytest.raises(Exception):  # KeyError gets raised by TestClient
        client.get("/countries/InvalidCountry/City/Month")


def test_invalid_city():
    """Test that invalid city raises KeyError (should be handled by API)"""
    with pytest.raises(Exception):  # KeyError gets raised by TestClient
        client.get("/countries/England/InvalidCity/January")


def test_invalid_month():
    """Test that invalid month raises KeyError (should be handled by API)"""
    with pytest.raises(Exception):  # KeyError gets raised by TestClient
        client.get("/countries/England/London/InvalidMonth")


def test_case_sensitivity():
    """Test that endpoints are case sensitive"""
    # These should fail because the data is case sensitive
    with pytest.raises(Exception):  # KeyError gets raised by TestClient
        client.get("/countries/england/london/january")  # lowercase
    
    with pytest.raises(Exception):  # KeyError gets raised by TestClient
        client.get("/countries/ENGLAND/LONDON/JANUARY")  # uppercase


# API Documentation Tests
def test_openapi_docs_available():
    """Test that FastAPI auto-generated docs are accessible"""
    response = client.get("/docs")
    assert response.status_code == 200


def test_openapi_json():
    """Test that OpenAPI JSON schema is available"""
    response = client.get("/openapi.json")
    assert response.status_code == 200
    schema = response.json()
    assert "paths" in schema
    assert "/" in schema["paths"]
    assert "/countries" in schema["paths"]